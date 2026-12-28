use netcare_extension_components::page;
use plugin_api::ui::{text, view};
use plugin_api::{Frame, Reply};

pub fn render(_: Frame) -> Reply {
    let metrics = [
        ("Hội thoại", "17", "Kênh hỗ trợ khách hàng"),
        ("Yêu cầu mở", "166", "Đang chờ phân loại và xử lý"),
        ("Sự cố", "3", "Cần nhóm kỹ thuật theo dõi"),
    ]
    .map(|(label, value, detail)| {
        view()
            .app_class("min-w-[170px] flex-1 gap-2 rounded-xl border border-slate-200 bg-white p-5")
            .child(text(label).app_class("text-sm font-semibold text-slate-600"))
            .child(text(value).app_class("text-3xl font-bold text-[#155577]"))
            .child(text(detail).app_class("text-xs text-slate-500"))
            .build()
    });
    Reply::new(
        (),
        page("Dashboard", "Tổng quan hoạt động hỗ trợ NetNam")
            .child(
                view()
                    .app_class("flex-row flex-wrap gap-3")
                    .children(metrics),
            )
            .child(
                view()
                    .app_class("gap-2 rounded-xl border border-slate-200 bg-white p-5")
                    .child(text("Theo dõi hôm nay").app_class("text-lg font-semibold"))
                    .child(
                        text(
                            "Yêu cầu triển khai cáp NCC và sự cố VAP đang được nhóm INF theo dõi.",
                        )
                        .app_class("text-sm text-slate-600"),
                    ),
            ),
    )
}
