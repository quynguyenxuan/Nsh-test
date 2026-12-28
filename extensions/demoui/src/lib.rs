use plugin_api::{
    Frame, Node, Reply,
    demo_catalog::DEMO_COMPONENTS,
    ui::{button, scroll, text, view},
};

pub fn render(frame: Frame) -> Reply {
    let selected = frame
        .event
        .as_ref()
        .and_then(|event| event.id.strip_prefix("example:"))
        .or_else(|| frame.state.as_str())
        .and_then(|selected| DEMO_COMPONENTS.iter().find(|(id, _)| *id == selected));

    let index = DEMO_COMPONENTS.iter().map(|&(id, label)| {
        let style = if selected.is_some_and(|(selected, _)| *selected == id) {
            "h-8 rounded-md border border-sky-200 bg-sky-50 px-3 text-sm text-sky-900"
        } else {
            "h-8 rounded-md border border-slate-200 bg-white px-3 text-sm text-slate-700"
        };
        button()
            .app_class(style)
            .child(label)
            .on_press(format!("example:{id}"))
            .build()
    });
    let preview = selected.map(|&(id, label)| {
        view()
            .app_class("gap-3 rounded-xl border border-slate-200 bg-white p-4 lg:p-6")
            .child(text(label).app_class("text-xl font-bold text-slate-900"))
            .child(Node::UiDemo { id: id.to_owned() })
            .build()
    });
    Reply::new(
        selected.map(|(id, _)| *id),
        scroll()
            .app_class("min-h-0 flex-1 bg-[#edf4f8] p-4 lg:p-6")
            .child(
                view()
                    .app_class("gap-4")
                    .child(text("Demo UI").app_class("text-2xl font-bold text-[#102f3e]"))
                    .child(
                        text(format!(
                            "{} nsh-ui component families. Pick an example to try it.",
                            DEMO_COMPONENTS.len()
                        ))
                        .app_class("text-sm text-slate-600"),
                    )
                    .children(preview)
                    .child(view().app_class("flex-row flex-wrap gap-2").children(index)),
            ),
    )
}
