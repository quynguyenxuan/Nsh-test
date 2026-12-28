mod runtime;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use plugin_api::Frame;
use runtime::WasmRuntime;

fn directory() -> PathBuf {
    std::env::var_os("NETCARE_PLUGINS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/wasm32-unknown-unknown/release"))
}

fn main() -> ExitCode {
    match run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let ids: Vec<_> = std::env::args().skip(1).collect();
    if !ids.is_empty() {
        let mut runtime = WasmRuntime::new(directory())?;
        for id in ids {
            let reply = runtime.run(
                &id,
                Frame {
                    page: id.clone(),
                    state: Default::default(),
                    event: None,
                },
            )?;
            println!("{id}: {} bytes", serde_json::to_vec(&reply)?.len());
        }
        return Ok(ExitCode::SUCCESS);
    }
    #[cfg(feature = "gui")]
    return Ok(gui::launch());
    #[cfg(not(feature = "gui"))]
    anyhow::bail!(
        "Enable --features gui to open the desktop app, or pass extension IDs to check them"
    )
}

#[cfg(feature = "gui")]
mod gui {
    use netcare_ui_host::{Run, Runtime};
    use nsh_core::prelude::*;
    use plugin_api::Frame;
    use std::process::{ExitCode, Termination};

    use super::{WasmRuntime, directory};

    #[cfg(target_os = "linux")]
    use nsh_platform_linux as platform;
    #[cfg(target_os = "macos")]
    use nsh_platform_macos as platform;
    #[cfg(target_os = "windows")]
    use nsh_platform_windows as platform;

    impl Runtime for WasmRuntime {
        fn run<'a>(&'a mut self, id: &'a str, frame: Frame) -> Run<'a> {
            Box::pin(
                async move { Self::run(self, id, frame).map_err(|error| format!("{error:#}")) },
            )
        }
    }

    #[component]
    pub fn App() -> impl IntoElement {
        let runtime = WasmRuntime::new(directory())
            .map(|runtime| Box::new(runtime) as Box<dyn Runtime>)
            .map_err(|error| format!("{error:#}"));
        netcare_ui_host::mount(runtime, "shell", "messages")
    }

    pub fn launch() -> ExitCode {
        let status = platform::run_app(
            platform::AppSource::Rust(platform::Root::of::<App>()),
            platform::AppOptions {
                title: "NetCare AI".into(),
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                app_id: "com.example.netcare".into(),
                size: (1440, 900),
                ..Default::default()
            },
        );
        status.report()
    }
}
