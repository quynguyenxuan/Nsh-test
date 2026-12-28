use plugin_api::{
    Frame, Reply,
    ui::{Container, Element, button, scroll, text, view},
};
use serde::{Deserialize, Serialize};

pub struct Item {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub status: &'static str,
}

#[derive(Default, Deserialize, Serialize)]
struct ListState {
    status: String,
    selected: String,
}

pub fn list(frame: Frame, title: &str, subtitle: &str, items: &[Item]) -> Reply {
    let mut state: ListState = serde_json::from_value(frame.state).unwrap_or_default();
    if let Some(event) = frame.event {
        if let Some(status) = event.id.strip_prefix("status:") {
            state.status = status.to_owned();
            state.selected.clear();
        } else if let Some(id) = event.id.strip_prefix("item:") {
            state.selected = if state.selected == id {
                String::new()
            } else {
                id.to_owned()
            };
        }
    }
    let filters = std::iter::once("").chain(
        items
            .iter()
            .map(|item| item.status)
            .collect::<std::collections::BTreeSet<_>>(),
    );
    let mut content = vec![
        view()
            .app_class("flex-row flex-wrap gap-2")
            .children(filters.map(|status| {
                button()
                    .app_class(if state.status == status {
                        "h-8 rounded bg-[#17688d] px-3 text-white"
                    } else {
                        "h-8 rounded bg-white px-3 text-slate-700"
                    })
                    .child(if status.is_empty() {
                        "Tất cả"
                    } else {
                        status
                    })
                    .on_press(format!("status:{status}"))
                    .build()
            }))
            .build(),
    ];
    for item in items
        .iter()
        .filter(|item| state.status.is_empty() || state.status == item.status)
    {
        let mut row = vec![
            button()
                .app_class("min-h-9 self-start rounded bg-transparent px-0 text-sm font-semibold text-[#17688d]")
                .child(format!("#{}  {}", item.id, item.title))
                .on_press(format!("item:{}", item.id))
                .build(),
            text(item.status).app_class("text-xs text-slate-600").build(),
        ];
        if state.selected == item.id {
            row.push(
                text(item.detail)
                    .app_class("text-sm text-slate-600")
                    .build(),
            );
        }
        content.push(
            view()
                .app_class("gap-2 rounded-lg border border-slate-200 bg-white p-3")
                .children(row)
                .build(),
        );
    }
    Reply::new(state, page(title, subtitle).children(content))
}

pub fn page(title: &str, subtitle: &str) -> Element<Container> {
    scroll()
        .app_class("min-h-0 flex-1 gap-3 bg-[#f1f5f8] p-4 md:p-6")
        .child(
            view()
                .app_class("gap-1 pb-2")
                .child(text(title).app_class("text-2xl font-bold text-[#102f3e]"))
                .child(text(subtitle).app_class("text-sm text-slate-600")),
        )
}
