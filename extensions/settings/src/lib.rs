use netcare_extension_components::page;
use plugin_api::ui::{button, text, view};
use plugin_api::{Frame, Reply};

pub fn render(frame: Frame) -> Reply {
    let mut notifications = frame.state.as_bool().unwrap_or(true);
    if frame.event.is_some_and(|event| event.id == "notifications") {
        notifications = !notifications;
    }
    Reply::new(
        notifications,
        page("Cài đặt", "Tùy chọn phiên làm việc").child(
            view()
                .app_class("gap-3 rounded-xl border border-slate-200 bg-white p-5")
                .child(
                    text("Thông báo trong ứng dụng")
                        .app_class("text-base font-semibold text-slate-800"),
                )
                .child(
                    text(if notifications {
                        "Thông báo đang bật cho phiên này."
                    } else {
                        "Thông báo đang tắt cho phiên này."
                    })
                    .app_class("text-sm text-slate-500"),
                )
                .child(
                    button()
                        .app_class("h-8 self-start rounded bg-sky-100 px-3 text-[#14618d]")
                        .child(if notifications {
                            "Tắt thông báo"
                        } else {
                            "Bật thông báo"
                        })
                        .on_press("notifications"),
                ),
        ),
    )
}
