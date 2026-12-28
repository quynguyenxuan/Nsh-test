use nsh_core::prelude::*;

#[derive(Clone, Default, PartialEq, JsObject)]
pub struct RequestOption {
    pub value: SharedString,
    pub label: SharedString,
}

#[derive(Clone, PartialEq, Props)]
pub struct RequestSelectProps {
    pub class: Prop<SharedString>,
    pub label: Prop<SharedString>,
    pub value: Prop<SharedString>,
    pub options: Prop<Vec<RequestOption>>,
    #[prop(default)]
    pub default_open: Prop<bool>,
}

#[derive(Clone, PartialEq, Props)]
pub struct RequestMenuProps {
    pub class: Prop<SharedString>,
    pub label: Prop<SharedString>,
    pub options: Prop<Vec<RequestOption>>,
    #[prop(default)]
    pub default_open: Prop<bool>,
}

#[derive(Clone, PartialEq, Event)]
pub enum RequestControlEvent {
    #[args(value)]
    Choose(SharedString),
}

#[component]
pub fn RequestSelect(
    props: RequestSelectProps,
    cx: Scope<RequestControlEvent>,
) -> impl IntoElement {
    nsh_ui::select()
        .app_class(move || Some(props.class.get()))
        .size(nsh_ui::Size::Sm)
        .accessibility_label(move || Some(props.label.get()))
        .default_open(props.default_open)
        .items(move || {
            props
                .options
                .get()
                .into_iter()
                .map(|option| nsh_ui::SelectItem::new(option.value, option.label))
                .collect::<Vec<_>>()
        })
        .value(move || Some(props.value.get()))
        .on_change(move |value: &Option<SharedString>| {
            if let Some(value) = value {
                cx.emit(RequestControlEvent::Choose(value.clone()));
            }
        })
}

#[component]
pub fn RequestMenu(props: RequestMenuProps, cx: Scope<RequestControlEvent>) -> impl IntoElement {
    nsh_ui::dropdown_menu()
        .default_open(props.default_open)
        .trigger(
            nsh_ui::button()
                .app_class(move || Some(props.class.get()))
                .variant(nsh_ui::ButtonVariant::Outline)
                .size(nsh_ui::Size::Sm)
                .child(text(props.label)),
        )
        .child(dynamic(move || {
            props
                .options
                .get()
                .into_iter()
                .map(|option| {
                    nsh_ui::dropdown_menu_item()
                        .child(option.label)
                        .on_select(move || {
                            cx.emit(RequestControlEvent::Choose(option.value.clone()))
                        })
                })
                .collect::<Vec<_>>()
        }))
}

#[component]
pub fn LazyRequestSelect(
    props: RequestSelectProps,
    cx: Scope<RequestControlEvent>,
) -> impl IntoElement {
    let activated = signal(false);
    dynamic(move || {
        if cfg!(target_arch = "wasm32") && !activated.get() {
            let value_label = props.label;
            nsh_ui::button()
                .app_class(move || Some(props.class.get()))
                .variant(nsh_ui::ButtonVariant::Outline)
                .size(nsh_ui::Size::Sm)
                .accessibility_label(move || Some(value_label.get()))
                .child(text(move || {
                    props.options.with(|options| {
                        options
                            .iter()
                            .find(|option| option.value == props.value.get())
                            .map(|option| option.label.clone())
                            .unwrap_or_else(|| value_label.get())
                    })
                }))
                .child("\u{2304}")
                .on_press(move |_: &nsh_ui::PressEvent| activated.set(true))
                .into_element()
        } else {
            ComponentElement::<RequestSelect>::by_name(RequestSelectProps {
                default_open: activated.get_untracked().into(),
                ..props.clone()
            })
            .on_event(move |event: &RequestControlEvent| cx.emit(event.clone()))
            .into_element()
        }
    })
}

#[component]
pub fn LazyRequestMenu(
    props: RequestMenuProps,
    cx: Scope<RequestControlEvent>,
) -> impl IntoElement {
    let activated = signal(false);
    dynamic(move || {
        if cfg!(target_arch = "wasm32") && !activated.get() {
            nsh_ui::button()
                .app_class(move || Some(props.class.get()))
                .variant(nsh_ui::ButtonVariant::Outline)
                .size(nsh_ui::Size::Sm)
                .child(text(props.label))
                .on_press(move |_: &nsh_ui::PressEvent| activated.set(true))
                .into_element()
        } else {
            ComponentElement::<RequestMenu>::by_name(RequestMenuProps {
                default_open: activated.get_untracked().into(),
                ..props.clone()
            })
            .on_event(move |event: &RequestControlEvent| cx.emit(event.clone()))
            .into_element()
        }
    })
}
