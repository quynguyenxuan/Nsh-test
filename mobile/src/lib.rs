use netcare_ui_host::{Run, Runtime};
use nsh_core::prelude::*;
use plugin_api::Frame;

struct NativeRuntime;

impl Runtime for NativeRuntime {
    fn run<'a>(&'a mut self, id: &'a str, frame: Frame) -> Run<'a> {
        Box::pin(async move {
            let render = match id {
                "shell" => netcare_ext_shell::render,
                "messages" => netcare_ext_messages::render_mobile,
                "dashboard" => netcare_ext_dashboard::render,
                "requests" => netcare_ext_requests::render,
                "tickets" => netcare_ext_tickets::render,
                "complaints" => netcare_ext_complaints::render,
                "shifts" => netcare_ext_shifts::render,
                "settings" => netcare_ext_settings::render,
                "demoui" => netcare_ext_demoui::render,
                _ => return Err(format!("Unknown extension: {id}")),
            };
            Ok(render(frame))
        })
    }
}

#[native_module("netcare/mobile")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    netcare_ui_host::mount(Ok(Box::new(NativeRuntime)), "shell", "messages")
}
