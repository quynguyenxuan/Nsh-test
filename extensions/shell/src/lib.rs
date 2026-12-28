use plugin_api::{
    Frame, Reply,
    ui::{button, input, page_slot, text, view},
};

const NAV: &[(&str, &str)] = &[
    ("dashboard", "▦  Dashboard"),
    ("messages", "▤  Tin nhắn"),
    ("complaints", "☷  Phàn nàn"),
    ("requests", "▣  Yêu cầu"),
    ("shifts", "◷  Phân ca"),
    ("tickets", "▱  Ticket"),
    ("settings", "⚙  Cài đặt"),
    ("demoui", "Demo UI"),
];

pub fn render(frame: Frame) -> Reply {
    let page = frame.page.as_str();
    let search = frame.event.as_ref().filter(|event| event.id == "search");
    let open = frame.event.as_ref().and_then(|event| {
        if let Some(query) = search {
            let query = query.value.trim().to_lowercase();
            return NAV
                .iter()
                .find(|(id, label)| {
                    !query.is_empty()
                        && (id.contains(&query) || label.to_lowercase().contains(&query))
                })
                .map(|(id, _)| (*id).to_owned());
        }
        NAV.iter()
            .find(|(id, _)| *id == event.id)
            .map(|(id, _)| (*id).to_owned())
    });
    let nav: Vec<_> = NAV
        .iter()
        .map(|(id, label)| {
            let style = if *id == page {
                "h-9 shrink-0 rounded-lg bg-[#194c65] border border-[#3699bf] px-2 text-white"
            } else {
                "h-9 shrink-0 rounded-lg bg-transparent px-2 text-[#b5cbd6] hover:bg-[#194052]"
            };
            button()
                .app_class(style)
                .child(*label)
                .on_press(*id)
                .build()
        })
        .collect();
    let header = view()
        .app_class("shrink-0 border-b border-[#2d87a6] bg-[#102f3e] px-3 py-2 lg:flex-row lg:items-center lg:gap-4")
        .child(
            view()
                .app_class("flex-row items-center gap-2")
                .child(text("✳").app_class("rounded-lg bg-[#226584] px-2 py-1 text-lg font-bold text-[#a7eee9]"))
                .child(text("NetCare AI").app_class("text-sm font-bold text-white")),
        )
        .child(view().app_class("min-w-0 flex-1 flex-row flex-wrap items-center gap-1").children(nav))
        .child(
            view()
                .app_class("hidden flex-row items-center gap-3 xl:flex")
                .child(
                    input()
                        .app_class("w-40 bg-[#224655] text-white")
                        .accessibility_label("Tìm trang")
                        .placeholder("⌕  Tìm trang…")
                        .on_submit("search"),
                )
                .child(text("NA").app_class("rounded-full bg-[#f5a321] px-2 py-1 text-sm font-bold text-white")),
        )
        .build();
    let mut result = Reply::new(
        (),
        view()
            .app_class("flex-1 bg-[#f2f5f7]")
            .child(header)
            .child(page_slot()),
    );
    result.open = open;
    result
}
