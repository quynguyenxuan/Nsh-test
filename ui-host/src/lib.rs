use std::{collections::HashMap, future::Future, pin::Pin, rc::Rc};

use futures_channel::mpsc;
use futures_util::StreamExt;
use nsh_core::{element::desktop::window as app_window, prelude::*};
use plugin_api::{Event, Frame, Node, Reply};
use serde_json::Value;

#[cfg(target_os = "android")]
mod mobile;
mod request_controls;
mod request_dialog;
use request_controls::{
    LazyRequestMenu, LazyRequestSelect, RequestControlEvent, RequestMenuProps, RequestOption,
    RequestSelectProps,
};
pub use request_controls::{RequestMenu, RequestSelect};
pub use request_dialog::RequestDialog;
use request_dialog::{RequestDialogEvent, RequestDialogProps};

pub type Run<'a> = Pin<Box<dyn Future<Output = Result<Reply, String>> + 'a>>;

pub trait Runtime {
    fn run<'a>(&'a mut self, id: &'a str, frame: Frame) -> Run<'a>;
}

struct Host {
    runtime: Box<dyn Runtime>,
    states: HashMap<String, Value>,
    shell: &'static str,
    page: String,
}

impl Host {
    async fn call(&mut self, plugin: &str, event: Option<Event>) -> Result<Reply, String> {
        let result = self
            .runtime
            .run(
                plugin,
                Frame {
                    page: self.page.clone(),
                    state: self.states.get(plugin).cloned().unwrap_or_default(),
                    event,
                },
            )
            .await?;
        self.states.insert(plugin.to_owned(), result.state.clone());
        Ok(result)
    }

    async fn update(&mut self, event: Option<(String, Event)>) -> Result<Screen, String> {
        let page = self.update_page(event).await;
        let shell = self.call(self.shell, None).await?.view;
        Ok(Screen {
            shell,
            page: Page {
                view: page,
                id: self.page.clone(),
            },
        })
    }

    async fn update_page(&mut self, event: Option<(String, Event)>) -> Result<Node, String> {
        if let Some((plugin, event)) = event.filter(|(id, _)| id == self.shell || id == &self.page)
        {
            let reply = self.call(&plugin, Some(event)).await?;
            if let Some(target) = reply.open {
                if target == self.shell {
                    return Err("Shell cannot be opened as a page".into());
                }
                self.page = target;
            } else if plugin == self.page {
                return Ok(reply.view);
            }
        }
        self.call(&self.page.clone(), None)
            .await
            .map(|reply| reply.view)
    }
}

#[derive(Clone, PartialEq)]
struct Screen {
    shell: Node,
    page: Page,
}

#[derive(Clone, PartialEq)]
struct Page {
    view: Result<Node, String>,
    id: String,
}

type Dispatch = Rc<dyn Fn(String, Event)>;

pub fn mount(
    runtime: Result<Box<dyn Runtime>, String>,
    shell: &'static str,
    start: &str,
) -> impl IntoElement {
    let host = runtime.map(|runtime| Host {
        runtime,
        states: HashMap::new(),
        shell,
        page: start.into(),
    });
    let shell_view = signal(None);
    let page = signal(None);
    let (sender, mut receiver) = mpsc::unbounded::<(String, Event)>();
    let dispatch: Dispatch = Rc::new(move |plugin, event| {
        let _ = sender.unbounded_send((plugin, event));
    });
    spawn(async move {
        let mut host = match host {
            Ok(host) => host,
            Err(error) => {
                shell_view.set(Some(Err(error)));
                return;
            }
        };
        let mut event = None;
        loop {
            match host.update(event).await {
                Ok(screen) => batch(|| {
                    page.set(Some(screen.page));
                    shell_view.set(Some(Ok(screen.shell)));
                }),
                Err(error) => shell_view.set(Some(Err(error))),
            }
            event = receiver.next().await;
            if event.is_none() {
                break;
            }
        }
    });
    #[cfg(target_os = "android")]
    let shell_status = computed(move || {
        shell_view.with(|view| {
            view.as_ref()
                .map(|result| result.as_ref().map(|_| ()).map_err(Clone::clone))
        })
    });
    app_window().id("main").content(move || {
        let dispatch = dispatch.clone();
        dynamic(move || {
            #[cfg(target_os = "android")]
            let state = shell_status.get();
            #[cfg(not(target_os = "android"))]
            let state = shell_view.get();
            match state {
                Some(result) => view()
                    .flex_1()
                    .test_id("netcare-ready")
                    .child(match result {
                        #[cfg(target_os = "android")]
                        Ok(()) => mobile::workspace(shell, page, &dispatch),
                        #[cfg(not(target_os = "android"))]
                        Ok(shell_view) => render(shell_view, shell, Some(page), &dispatch),
                        Err(error) => text(error).app_class("p-4 text-red-800").into_element(),
                    })
                    .into_element(),
                None => text("Loading workspace...")
                    .app_class("p-4 text-sm text-slate-600")
                    .into_element(),
            }
        })
    })
}

fn render(
    node: Node,
    owner: &str,
    slot: Option<Signal<Option<Page>>>,
    dispatch: &Dispatch,
) -> AnyElement {
    match node {
        Node::Layout { class, children } => view()
            .app_class(class)
            .children(
                children
                    .into_iter()
                    .map(|node| render(node, owner, slot, dispatch)),
            )
            .into_element(),
        Node::Scroll { class, children } => scroll()
            .app_class(class)
            .children(
                children
                    .into_iter()
                    .map(|node| render(node, owner, slot, dispatch)),
            )
            .into_element(),
        Node::Text { class, value } => text(value).app_class(class).into_element(),
        Node::Button {
            class,
            label,
            action,
        } => {
            let owner = owner.to_owned();
            let dispatch = dispatch.clone();
            nsh_ui::button()
                .app_class(class)
                .on_press(move |_: &nsh_ui::PressEvent| {
                    dispatch(
                        owner.clone(),
                        Event {
                            id: action.clone(),
                            value: String::new(),
                        },
                    )
                })
                .child(label)
                .into_element()
        }
        Node::Input {
            class,
            label,
            placeholder,
            value,
            action,
        } => {
            let owner = owner.to_owned();
            let dispatch = dispatch.clone();
            nsh_ui::input()
                .app_class(class)
                .placeholder(placeholder)
                .accessibility_label(label)
                .default_value(value)
                .on_submit(move |value: &String| {
                    dispatch(
                        owner.clone(),
                        Event {
                            id: action.clone(),
                            value: value.clone(),
                        },
                    )
                })
                .into_element()
        }
        Node::Select {
            class,
            label,
            value,
            options,
            action,
        } => {
            let owner = owner.to_owned();
            let dispatch = dispatch.clone();
            ComponentElement::<LazyRequestSelect>::__new(RequestSelectProps {
                class: class.into(),
                label: label.into(),
                value: value.into(),
                options: options
                    .into_iter()
                    .map(|choice| RequestOption {
                        value: choice.value.into(),
                        label: choice.label.into(),
                    })
                    .collect::<Vec<_>>()
                    .into(),
                default_open: false.into(),
            })
            .on_event(
                move |RequestControlEvent::Choose(value): &RequestControlEvent| {
                    dispatch(
                        owner.clone(),
                        Event {
                            id: action.clone(),
                            value: value.to_string(),
                        },
                    );
                },
            )
            .into_element()
        }
        Node::Menu {
            class,
            label,
            options,
        } => {
            let owner = owner.to_owned();
            let dispatch = dispatch.clone();
            ComponentElement::<LazyRequestMenu>::__new(RequestMenuProps {
                class: class.into(),
                label: label.into(),
                options: options
                    .into_iter()
                    .map(|choice| RequestOption {
                        value: choice.value.into(),
                        label: choice.label.into(),
                    })
                    .collect::<Vec<_>>()
                    .into(),
                default_open: false.into(),
            })
            .on_event(
                move |RequestControlEvent::Choose(action): &RequestControlEvent| {
                    dispatch(
                        owner.clone(),
                        Event {
                            id: action.to_string(),
                            value: String::new(),
                        },
                    );
                },
            )
            .into_element()
        }
        Node::Dialog {
            title,
            description,
            close_label,
            close_action,
            children,
        } => {
            let content = view().app_class("gap-2").children(
                children
                    .into_iter()
                    .map(|child| render(child, owner, slot, dispatch)),
            );
            let owner = owner.to_owned();
            let dispatch = dispatch.clone();
            ComponentElement::<RequestDialog>::by_name(RequestDialogProps {
                title: title.into(),
                description: description.into(),
                close_label: close_label.into(),
                children: Default::default(),
            })
            .on_event(move |_: &RequestDialogEvent| {
                dispatch(
                    owner.clone(),
                    Event {
                        id: close_action.clone(),
                        value: String::new(),
                    },
                );
            })
            .child(content)
            .into_element()
        }
        Node::UiDemo { id } => demo::render(&id),
        Node::Page => {
            let dispatch = dispatch.clone();
            dynamic(move || match slot.and_then(|page| page.get()) {
                Some(Page { view: Ok(page), id }) => render(page, &id, None, &dispatch),
                Some(Page {
                    view: Err(error), ..
                }) => text(error).app_class("p-4 text-red-800").into_element(),
                None => view().into_element(),
            })
        }
    }
}
pub mod demo;
