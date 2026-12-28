use nsh_core::prelude::*;

/// Content for a request details overlay.
#[derive(Clone, PartialEq, Props)]
pub struct RequestDialogProps {
    pub title: Prop<SharedString>,
    pub description: Prop<SharedString>,
    pub close_label: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[derive(Clone, PartialEq, Event)]
pub enum RequestDialogEvent {
    Close,
}

/// A details dialog loaded on demand by the web host.
#[component]
pub fn RequestDialog(props: RequestDialogProps, cx: Scope<RequestDialogEvent>) -> impl IntoElement {
    nsh_ui::dialog()
        .open(Some(true))
        .on_open_change(move |event: &nsh_ui::DialogEvent| {
            if let nsh_ui::DialogEvent::OpenChange(false, _) = event {
                cx.emit(RequestDialogEvent::Close);
            }
        })
        .child(
            nsh_ui::dialog_content()
                .child(
                    nsh_ui::dialog_header()
                        .child(nsh_ui::dialog_title().child(text(props.title)))
                        .child(nsh_ui::dialog_description().child(text(props.description))),
                )
                .child(props.children)
                .child(
                    nsh_ui::dialog_footer()
                        .child(nsh_ui::dialog_close().child(text(props.close_label))),
                ),
        )
}
