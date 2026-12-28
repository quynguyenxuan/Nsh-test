use std::{
    rc::Rc,
    sync::{Arc, Mutex},
};

use futures_channel::oneshot;
use nsh::jni::{
    errors::Error as JniError,
    objects::{GlobalRef, JValue},
};
use nsh_base::{SheetEvent, nav_page, nav_stack, sheet};
use nsh_core::{
    element::StyleRefinement,
    mobile::{TabBarItem, TabIcon, tab_bar},
    overlay::Placement,
    prelude::*,
};
use plugin_api::Event;

use super::{Dispatch, Page, render};

const TABS: [(&str, &str, &str); 3] = [
    ("messages", "Tin nh\u{1eaf}n", "android:ic_dialog_email"),
    (
        "requests",
        "Y\u{00ea}u c\u{1ea7}u",
        "android:ic_menu_agenda",
    ),
    ("dashboard", "Dashboard", "android:ic_menu_view"),
];
const DRAWER: [(&str, &str); 5] = [
    ("complaints", "Ph\u{00e0}n n\u{00e0}n"),
    ("shifts", "Ph\u{00e2}n ca"),
    ("tickets", "Ticket"),
    ("settings", "C\u{00e0}i \u{0111}\u{1eb7}t"),
    ("demoui", "Demo UI"),
];

const INK: u32 = 0x17212b;
const BLUE: u32 = 0x2481cc;
const TAB_ICONS: [&str; 3] = [
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 15a2 2 0 0 1-2 2H8l-4 3V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2zM8 9h8m-8 4h6"/></svg>"##,
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="5" width="14" height="16" rx="2"/><rect x="9" y="3" width="6" height="4" rx="1"/><path d="M9 12h6m-6 4h6"/></svg>"##,
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="6" height="7" rx="1.5"/><rect x="14" y="4" width="6" height="4" rx="1.5"/><rect x="14" y="12" width="6" height="8" rx="1.5"/><rect x="4" y="15" width="6" height="5" rx="1.5"/></svg>"##,
];

pub(super) fn workspace(
    shell: &'static str,
    page: Signal<Option<Page>>,
    dispatch: &Dispatch,
) -> AnyElement {
    let drawer_open = signal(false);
    let primary = signal(None::<Page>);
    effect(move || {
        if let Some(active) = page.get()
            && TABS.iter().any(|(id, ..)| *id == active.id)
        {
            primary.set(Some(active));
        }
    });
    let go = {
        let dispatch = dispatch.clone();
        Rc::new(move |id: &str| {
            dispatch(
                shell.into(),
                Event {
                    id: id.into(),
                    value: String::new(),
                },
            )
        })
    };
    let primary_body = dispatch.clone();
    let secondary_body = dispatch.clone();
    let back = go.clone();
    let tab_change = go.clone();
    let drawer_change = go;

    view()
        .flex_1()
        .app_class("bg-[#f3f6f9]")
        .child(
            nav_stack()
                .flex_1()
                .child(
                    nav_page()
                        .key("primary")
                        .header_style_with(toolbar_style)
                        .title(move || {
                            primary
                                .with(|page| page.as_ref().map_or("NetCare AI", |p| title(&p.id)))
                        })
                        .header_left(drawer_button(drawer_open))
                        .child(dynamic(move || page_content(primary.get(), &primary_body))),
                )
                .child(dynamic(move || {
                    let active = page.get()?;
                    if TABS.iter().any(|(id, ..)| *id == active.id) {
                        return None;
                    }
                    let back = back.clone();
                    Some(
                        nav_page()
                            .key(active.id.clone())
                            .header_style_with(toolbar_style)
                            .title(title(&active.id))
                            .hides_bottom_bar_when_pushed(true)
                            .header_right(drawer_button(drawer_open))
                            .on_dismiss(move || {
                                if let Some(primary) = primary.get_untracked() {
                                    back(&primary.id);
                                }
                            })
                            .child(page_content(Some(active), &secondary_body)),
                    )
                })),
        )
        .child(
            tab_bar()
                .items(
                    TABS.iter().zip(TAB_ICONS).map(|((_, label, fallback), svg)| {
                        TabBarItem::new(*label).icon(TabIcon::svg_with_fallback(svg, *fallback))
                    }).collect::<Vec<_>>(),
                )
                .app_class("shrink-0 border-t border-[#e6ebf0] bg-white")
                .selected_index(move || {
                    primary.with(|page| {
                        page.as_ref()
                            .and_then(|p| TABS.iter().position(|(id, ..)| *id == p.id))
                            .unwrap_or(0) as u32
                    })
                })
                .on_change(move |index: &u32| {
                    if let Some((id, ..)) = TABS.get(*index as usize) {
                        tab_change(id);
                    }
                }),
        )
        .child(
            sheet()
                .side(Placement::Left)
                .open(move || Some(drawer_open.get()))
                .on_open_change(move |event: &SheetEvent| {
                    if let SheetEvent::OpenChange(open, _) = event {
                        drawer_open.set(*open);
                    }
                })
                .accessibility_label("Navigation menu")
                .popup_class(Some("w-[280px] max-w-[85%] bg-white".into()))
                .child(
                    scroll()
                        .flex_1()
                        .app_class("gap-2 p-4 pt-safe pb-safe")
                        .child(view().app_class("mb-2 gap-2 border-b border-[#e6ebf0] px-3 py-3")
                            .child(view().app_class("h-12 w-12 items-center justify-center rounded-full bg-[#2481cc]")
                                .child(text("NA").app_class("text-base font-semibold text-white")))
                            .child(text("NetCare AI").app_class("text-base font-semibold text-[#17212b]")))
                        .children(
                            TABS.iter()
                                .map(|(id, label, _)| (*id, *label))
                                .chain(DRAWER)
                                .map(|(id, label)| {
                                    let go = drawer_change.clone();
                                    nsh_ui::button()
                                        .variant(nsh_ui::ButtonVariant::Ghost)
                                        .app_class(move || if page.with(|active| active.as_ref().is_some_and(|active| active.id == id)) {
                                            Some("justify-start rounded-lg bg-[#e9f4fc] font-semibold text-[#2481cc]".into())
                                        } else {
                                            Some("justify-start rounded-lg text-[#17212b]".into())
                                        })
                                        .child(label)
                                        .on_press(move |_: &nsh_ui::PressEvent| {
                                            drawer_open.set(false);
                                            go(id);
                                        })
                                }),
                        ),
                ),
        )
        .into_element()
}

fn toolbar_style(style: StyleRefinement) -> StyleRefinement {
    style
        .bg(rgb(0xffffff))
        .text_color(rgb(INK))
        .tint_color(rgb(BLUE))
}

fn drawer_button(open: Signal<bool>) -> impl IntoElement {
    nsh_ui::button()
        .variant(nsh_ui::ButtonVariant::Ghost)
        .size(nsh_ui::Size::Sm)
        .app_class(
            "h-11 w-11 items-center justify-center rounded-full bg-transparent active:bg-[#e9f4fc]",
        )
        .child(text("\u{2630}").app_class("text-lg text-[#748391]"))
        .accessibility_label("Open navigation menu")
        .on_press(move |_: &nsh_ui::PressEvent| open.set(true))
}

fn title(id: &str) -> &'static str {
    TABS.iter()
        .find_map(|(key, title, _)| (*key == id).then_some(*title))
        .or_else(|| {
            DRAWER
                .iter()
                .find_map(|(key, title)| (*key == id).then_some(*title))
        })
        .unwrap_or("NetCare AI")
}

fn page_content(page: Option<Page>, dispatch: &Dispatch) -> AnyElement {
    match page {
        Some(Page { view: Ok(node), id }) => render(node, &id, None, dispatch),
        Some(Page {
            view: Err(error), ..
        }) => text(error).app_class("p-4 text-red-800").into_element(),
        None => text("Loading workspace...")
            .app_class("p-4 text-slate-600")
            .into_element(),
    }
}

type Date = [i32; 3]; // Android uses a zero-based month.
const PICKER_TITLE: &str = "Ch\u{1ecd}n ng\u{00e0}y \u{0111}\u{1ebf}n h\u{1ea1}n";

pub(super) fn date_picker() -> impl IntoElement {
    let selected = signal(None::<Date>);
    let pending = signal(false);
    let error = signal(false);
    view()
        .app_class("gap-3 rounded-xl border border-[#e6ebf0] bg-white p-3")
        .child(text("ANDROID").app_class("text-[10px] font-semibold tracking-wide text-[#2481cc]"))
        .child(
            view()
                .gap_1()
                .child(
                    text("Ng\u{00e0}y \u{0111}\u{1ebf}n h\u{1ea1}n")
                        .app_class("text-base font-semibold text-[#17212b]"),
                )
                .child(
                    text(move || {
                        selected.get().map_or_else(
                            || "Ch\u{01b0}a ch\u{1ecd}n ng\u{00e0}y".into(),
                            |[y, m, d]| format!("{d:02}/{:02}/{y}", m + 1),
                        )
                    })
                    .app_class("text-sm text-[#748391]"),
                ),
        )
        .child(
            nsh_ui::button()
                .icon(nsh_ui::IconName::Calendar)
                .variant(nsh_ui::ButtonVariant::Ghost)
                .app_class("self-start rounded-full bg-[#e9f4fc] px-4 text-[#2481cc]")
                .disabled(move || pending.get())
                .accessibility_label(PICKER_TITLE)
                .child(text(move || {
                    if selected.get().is_some() {
                        "\u{0110}\u{1ed5}i ng\u{00e0}y"
                    } else {
                        "Ch\u{1ecd}n ng\u{00e0}y"
                    }
                }))
                .on_press(move |_: &nsh_ui::PressEvent| {
                    if pending.get_untracked() {
                        return;
                    }
                    pending.set(true);
                    error.set(false);
                    let current = selected.get_untracked();
                    spawn(async move {
                        let (tx, rx) = oneshot::channel();
                        match run_on_main_thread(move || show_date_picker(current, tx)).await {
                            Ok(Ok(_listeners)) => {
                                if let Ok(Some(date)) = rx.await {
                                    selected.set(Some(date));
                                }
                            }
                            _ => error.set(true),
                        }
                        pending.set(false);
                    });
                }),
        )
        .child(dynamic(move || {
            error.get().then(|| {
                text("Kh\u{00f4}ng m\u{1edf} \u{0111}\u{01b0}\u{1ee3}c l\u{1ecb}ch Android.")
                    .app_class("text-sm text-red-700")
            })
        }))
}

fn show_date_picker(
    current: Option<Date>,
    tx: oneshot::Sender<Option<Date>>,
) -> Result<(nsh::proxy::Proxy, nsh::proxy::Proxy, GlobalRef), JniError> {
    nsh::with_env(|env| {
        let activity =
            nsh::presenting_activity(env)?.ok_or(JniError::NullPtr("Android activity"))?;
        let date = match current {
            Some(date) => date,
            None => {
                let calendar = env
                    .call_static_method(
                        "java/util/Calendar",
                        "getInstance",
                        "()Ljava/util/Calendar;",
                        &[],
                    )?
                    .l()?;
                let mut date = [0; 3];
                for (value, field) in date.iter_mut().zip([1, 2, 5]) {
                    *value = env
                        .call_method(&calendar, "get", "(I)I", &[JValue::Int(field)])?
                        .i()?;
                }
                date
            }
        };
        let sender = Arc::new(Mutex::new(Some(tx)));
        let chosen = sender.clone();
        let listener = nsh::proxy::implement(
            env,
            &["android.app.DatePickerDialog$OnDateSetListener"],
            move |env, _, args| {
                let mut date = [0; 3];
                for (index, value) in date.iter_mut().enumerate() {
                    let boxed = env.get_object_array_element(args, 1 + index as i32)?;
                    *value = env.call_method(boxed, "intValue", "()I", &[])?.i()?;
                }
                if let Some(tx) = chosen.lock().unwrap_or_else(|e| e.into_inner()).take() {
                    let _ = tx.send(Some(date));
                }
                Ok(None)
            },
        )?;
        let dismiss = nsh::proxy::implement(
            env,
            &["android.content.DialogInterface$OnDismissListener"],
            move |_, _, _| {
                if let Some(tx) = sender.lock().unwrap_or_else(|e| e.into_inner()).take() {
                    let _ = tx.send(None);
                }
                Ok(None)
            },
        )?;
        let dialog = env.new_object(
            "android/app/DatePickerDialog",
            "(Landroid/content/Context;Landroid/app/DatePickerDialog$OnDateSetListener;III)V",
            &[
                JValue::Object(activity.as_obj()),
                JValue::Object(listener.as_obj()),
                JValue::Int(date[0]),
                JValue::Int(date[1]),
                JValue::Int(date[2]),
            ],
        )?;
        env.call_method(
            &dialog,
            "setOnDismissListener",
            "(Landroid/content/DialogInterface$OnDismissListener;)V",
            &[JValue::Object(dismiss.as_obj())],
        )?;
        let title = env.new_string(PICKER_TITLE)?;
        env.call_method(
            &dialog,
            "setTitle",
            "(Ljava/lang/CharSequence;)V",
            &[JValue::Object(title.as_ref())],
        )?;
        env.call_method(&dialog, "show", "()V", &[])?;
        for which in [-1, -2] {
            let button = env
                .call_method(
                    &dialog,
                    "getButton",
                    "(I)Landroid/widget/Button;",
                    &[JValue::Int(which)],
                )?
                .l()?;
            if !button.is_null() {
                env.call_method(
                    button,
                    "setTextColor",
                    "(I)V",
                    &[JValue::Int((0xff000000 | BLUE) as i32)],
                )?;
            }
        }
        Ok((listener, dismiss, env.new_global_ref(dialog)?))
    })
}
