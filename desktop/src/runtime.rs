use std::{collections::HashMap, path::PathBuf};

use anyhow::{Context, Result, ensure};
use plugin_api::{ABI_VERSION, Frame, MAX_MESSAGE, Reply};
use wasmtime::{
    Config, Engine, Instance, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc,
};

const FUEL: u64 = 20_000_000;
const MAX_MODULE: u64 = 8 * 1024 * 1024;

pub struct WasmRuntime {
    engine: Engine,
    directory: PathBuf,
    extensions: HashMap<String, Extension>,
}

impl WasmRuntime {
    pub fn new(directory: PathBuf) -> Result<Self> {
        let engine = Engine::new(Config::new().consume_fuel(true))?;
        Ok(Self {
            engine,
            directory,
            extensions: HashMap::new(),
        })
    }

    pub fn run(&mut self, id: &str, frame: Frame) -> Result<Reply> {
        ensure!(
            !id.is_empty()
                && id.len() <= 48
                && id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
            "Invalid extension ID"
        );
        if !self.extensions.contains_key(id) {
            ensure!(self.extensions.len() < 32, "Too many loaded extensions");
            let path = self.directory.join(format!("{id}.wasm"));
            let bytes =
                std::fs::read(&path).with_context(|| format!("Loading {}", path.display()))?;
            ensure!(
                bytes.len() as u64 <= MAX_MODULE,
                "Extension module is too large"
            );
            self.extensions
                .insert(id.to_owned(), Extension::load(&self.engine, &bytes)?);
        }
        self.extensions
            .get_mut(id)
            .expect("extension is loaded")
            .run(frame)
            .with_context(|| format!("Running extension {id}"))
    }
}

struct Extension {
    store: Store<StoreLimits>,
    memory: Memory,
    input: TypedFunc<u32, u32>,
    run: TypedFunc<(), u64>,
}

impl Extension {
    fn load(engine: &Engine, bytes: &[u8]) -> Result<Self> {
        let module = Module::new(engine, bytes)?;
        let limits = StoreLimitsBuilder::new()
            .memory_size(16 * 1024 * 1024)
            .memories(1)
            .instances(1)
            .tables(1)
            .table_elements(4096)
            .build();
        let mut store = Store::new(engine, limits);
        store.limiter(|limits| limits);
        store.set_fuel(FUEL)?;
        let instance = Instance::new(&mut store, &module, &[])?;
        let abi = instance.get_typed_func::<(), u32>(&mut store, "extension_abi_version")?;
        ensure!(
            abi.call(&mut store, ())? == ABI_VERSION,
            "Unsupported extension ABI version"
        );
        let memory = instance
            .get_memory(&mut store, "memory")
            .context("Extension did not export memory")?;
        let input = instance.get_typed_func(&mut store, "extension_input")?;
        let run = instance.get_typed_func(&mut store, "extension_run")?;
        Ok(Self {
            store,
            memory,
            input,
            run,
        })
    }

    fn run(&mut self, frame: Frame) -> Result<Reply> {
        let request = serde_json::to_vec(&frame)?;
        ensure!(request.len() <= MAX_MESSAGE, "Extension input is too large");
        self.store.set_fuel(FUEL)?;
        let ptr = self.input.call(&mut self.store, request.len() as u32)?;
        ensure!(ptr != 0, "Extension rejected input");
        self.memory.write(&mut self.store, ptr as usize, &request)?;
        let packed = self.run.call(&mut self.store, ())?;
        let ptr = packed as u32 as usize;
        let len = (packed >> 32) as usize;
        ensure!(
            (1..=MAX_MESSAGE).contains(&len),
            "Invalid extension output length"
        );
        let mut output = vec![0; len];
        self.memory.read(&self.store, ptr, &mut output)?;
        Ok(serde_json::from_slice(&output)?)
    }
}
