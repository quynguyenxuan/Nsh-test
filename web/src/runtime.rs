use std::collections::HashMap;

use js_sys::{Function, Object, Reflect, Uint8Array, WebAssembly};
use netcare_ui_host::{Run, Runtime};
use plugin_api::{ABI_VERSION, Frame, MAX_MESSAGE, Reply};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

pub struct BrowserRuntime {
    window: web_sys::Window,
    starting: HashMap<&'static str, JsFuture>,
    extensions: HashMap<String, Extension>,
}

impl BrowserRuntime {
    pub fn new(start: [&'static str; 2]) -> Result<Self, String> {
        let window = web_sys::window().ok_or("Browser window unavailable")?;
        let starting = start
            .into_iter()
            .map(|id| (id, Extension::start(&window, id)))
            .collect();
        Ok(Self {
            window,
            starting,
            extensions: HashMap::new(),
        })
    }
}

impl Runtime for BrowserRuntime {
    fn run<'a>(&'a mut self, id: &'a str, frame: Frame) -> Run<'a> {
        Box::pin(async move {
            if !valid_id(id) {
                return Err("Invalid extension ID".into());
            }
            if !self.extensions.contains_key(id) {
                let loading = self
                    .starting
                    .remove(id)
                    .unwrap_or_else(|| Extension::start(&self.window, id));
                let extension = Extension::finish(loading)
                    .await
                    .map_err(|error| format!("Loading {id}: {error}"))?;
                self.extensions.insert(id.to_owned(), extension);
            }
            self.extensions[id]
                .run(frame)
                .map_err(|error| format!("Running {id}: {error}"))
        })
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

struct Extension {
    memory: WebAssembly::Memory,
    input: Function,
    run: Function,
}

impl Extension {
    fn start(window: &web_sys::Window, id: &str) -> JsFuture {
        let response = window.fetch_with_str(&format!("extensions/{id}.wasm"));
        JsFuture::from(WebAssembly::instantiate_streaming(
            response.as_ref(),
            &Object::new(),
        ))
    }

    async fn finish(loading: JsFuture) -> Result<Self, String> {
        let result = loading.await.map_err(js_error)?;
        let instance = export::<WebAssembly::Instance>(&result, "instance")?;
        let exports = instance.exports();
        let abi = export::<Function>(&exports, "extension_abi_version")?;
        if abi.call0(&JsValue::UNDEFINED).map_err(js_error)?.as_f64()
            != Some(f64::from(ABI_VERSION))
        {
            return Err("Unsupported extension ABI version".into());
        }
        Ok(Self {
            memory: export(&exports, "memory")?,
            input: export(&exports, "extension_input")?,
            run: export(&exports, "extension_run")?,
        })
    }

    fn run(&self, frame: Frame) -> Result<Reply, String> {
        let bytes = serde_json::to_vec(&frame).map_err(|error| error.to_string())?;
        if bytes.len() > MAX_MESSAGE {
            return Err("Extension input is too large".into());
        }
        let len = bytes.len() as u32;
        let ptr = self
            .input
            .call1(&JsValue::UNDEFINED, &JsValue::from(len))
            .map_err(js_error)?
            .as_f64()
            .ok_or("Invalid extension input pointer")? as i32 as u32;
        self.memory_range(ptr, len)?.copy_from(&bytes);
        let packed = self.run.call0(&JsValue::UNDEFINED).map_err(js_error)?;
        let packed = u64::try_from(packed).map_err(|_| "Invalid extension output")?;
        let len = (packed >> 32) as u32;
        if !(1..=MAX_MESSAGE as u32).contains(&len) {
            return Err("Invalid extension output length".into());
        }
        let bytes = self.memory_range(packed as u32, len)?.to_vec();
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())
    }

    fn memory_range(&self, ptr: u32, len: u32) -> Result<Uint8Array, String> {
        let bytes = Uint8Array::new(&self.memory.buffer());
        let end = ptr.checked_add(len).filter(|&end| end <= bytes.length());
        match end {
            Some(end) if ptr != 0 => Ok(bytes.subarray(ptr, end)),
            _ => Err("Invalid extension memory range".into()),
        }
    }
}

fn export<T: JsCast>(object: &JsValue, name: &str) -> Result<T, String> {
    Reflect::get(object, &JsValue::from(name))
        .map_err(js_error)?
        .dyn_into()
        .map_err(|_| format!("Missing or invalid {name}"))
}

fn js_error(value: JsValue) -> String {
    format!("{value:?}")
}
