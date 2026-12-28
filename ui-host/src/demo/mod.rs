use nsh_core::prelude::*;
use nsh_ui as ui;

macro_rules! examples {
    ($($id:literal => $name:ident $body:block)*) => {
        $(#[component] pub fn $name() -> impl IntoElement $body)*

        pub(crate) fn render(id: &str) -> AnyElement {
            match id {
                $($id => ComponentElement::<$name>::by_name(()).into_element(),)*
                _ => text("Unknown component example").into_element(),
            }
        }
    };
}

examples! {
    "accordion" => DemoAccordion {
        let open = signal(Vec::<SharedString>::new());
        ui::accordion().value(move || open.get()).on_change(move |v: &Vec<SharedString>| open.set(v.clone()))
            .child(ui::accordion_item().value("setup")
                .child(ui::accordion_trigger().child("How do I start?"))
                .child(ui::accordion_panel().child("Choose a component from the gallery.")))
    }
    "alert" => DemoAlert {
        ui::alert().icon(Some(ui::IconName::OctagonX)).variant(ui::AlertVariant::Destructive)
            .child(ui::alert_title().child("Connection lost"))
            .child(ui::alert_description().child("Changes are saved locally until you reconnect."))
    }
    "alert-dialog" => DemoAlertDialog {
        let confirmed = signal(false);
        view().gap_2()
            .child(ui::alert_dialog().trigger(ui::button().child("Confirm archive"))
                .child(ui::alert_dialog_content()
                    .child(ui::alert_dialog_header()
                        .child(ui::alert_dialog_title().child("Archive this sample?"))
                        .child(ui::alert_dialog_description().child("This only changes the demo state.")))
                    .child(ui::alert_dialog_footer()
                        .child(ui::alert_dialog_cancel().child("Cancel"))
                        .child(ui::alert_dialog_action().on_press(move |_: &_| confirmed.set(true)).child("Archive")))))
            .child(text(move || if confirmed.get() { "Archived" } else { "Active" }))
    }
    "avatar" => DemoAvatar {
        ui::avatar_group().total(5).overflow(ui::avatar_group_count().child("+2"))
            .child(ui::avatar().name("Ada Lovelace"))
            .child(ui::avatar().name("Grace Hopper"))
            .child(ui::avatar().name("Alan Turing"))
    }
    "badge" => DemoBadge {
        view().flex_row().gap_2()
            .child(ui::badge().child("New"))
            .child(ui::badge().variant(ui::BadgeVariant::Outline).child("Draft"))
            .child(ui::badge().variant(ui::BadgeVariant::Destructive).child("Blocked"))
    }
    "breadcrumb" => DemoBreadcrumb {
        ui::breadcrumb().child(ui::breadcrumb_list()
            .child(ui::breadcrumb_item().child(ui::breadcrumb_link().href("/demoui").child("Demo UI")))
            .child(ui::breadcrumb_separator())
            .child(ui::breadcrumb_item().child(ui::breadcrumb_page().child("Components"))))
    }
    "button" => DemoButton {
        let presses = signal(0_u32);
        view().flex_row().gap_2().items_center()
            .child(ui::button().on_press(move |_: &_| presses.update(|n| *n += 1)).child("Run"))
            .child(ui::button().variant(ui::ButtonVariant::Outline).on_press(move |_: &_| presses.set(0)).child("Reset"))
            .child(text(move || format!("Runs: {}", presses.get())))
    }
    "button-group" => DemoButtonGroup {
        let page = signal(1_u32);
        ui::button_group().accessibility_label("Page actions")
            .child(ui::button().on_press(move |_: &_| page.update(|n| *n = n.saturating_sub(1).max(1))).child("Previous"))
            .child(ui::button_group_separator())
            .child(ui::button_group_text().child(text(move || format!("Page {}", page.get()))))
            .child(ui::button_group_separator())
            .child(ui::button().on_press(move |_: &_| page.update(|n| *n += 1)).child("Next"))
    }
    "calendar" => DemoCalendar {
        let day = signal(ui::Date::from(ui::chrono::NaiveDate::from_ymd_opt(2026, 10, 25).unwrap()));
        ui::calendar().value(move || ui::CalendarValue::Controlled(day.get())).on_change(move |v: &ui::Date| day.set(*v))
    }
    "card" => DemoCard {
        ui::card().app_class(Some("w-full max-w-sm".into()))
            .child(ui::card_header().child(ui::card_title().child("Service overview"))
                .child(ui::card_description().child("A summary of this workspace.")))
            .child(ui::card_content().child("Four open requests"))
            .child(ui::card_footer().child(ui::badge().child("Live")))
    }
    "checkbox" => DemoCheckbox {
        let checked = signal(false);
        ui::checkbox().checked(move || checked.get()).on_change(move |value: &bool| checked.set(*value))
            .child(text("Include archived requests"))
    }
    "combobox" => DemoCombobox {
        let value = signal(Vec::<SharedString>::new());
        ui::combobox().items(team_options()).value(move || Some(value.get()))
            .on_change(move |next: &Vec<SharedString>| value.set(next.clone()))
            .placeholder("Search teams").accessibility_label("Team")
    }
    "command" => DemoCommand {
        let selected = signal(SharedString::from("No command selected"));
        view().gap_2().child(ui::command().items(vec![ui::CommandItem::new("Inbox", "Inbox"), ui::CommandItem::new("Settings", "Settings")])
            .placeholder("Search commands").on_select(move |id: &SharedString| selected.set(id.clone())))
            .child(text(move || selected.get()))
    }
    "context-menu" => DemoContextMenu {
        let action = signal(false);
        ui::context_menu().trigger(view().app_class("rounded-md border p-4")
            .child(text(move || if action.get() { "Pinned" } else { "Right-click or long-press here" })))
            .child(ui::dropdown_menu_item().child("Pin").on_select(move || action.set(true)))
    }
    "data-table" => DemoDataTable {
        let mut subject = ui::DataTableColumn::default();
        subject.key = "subject".into();
        subject.title = Some("Subject".into());
        subject.sortable = true;
        let mut score = ui::DataTableColumn::default();
        score.key = "score".into();
        score.title = Some("Score".into());
        score.sortable = true;
        ui::data_table().app_class(Some("h-56 w-full".into())).accessibility_label("Requests")
            .columns(vec![subject, score]).data(ui::DataTableRows::new(3)
                .texts("subject", ["Fiber", "Router", "VPN"]).numbers("score", [98.0, 91.0, 80.0]))
    }
    "date-picker" => DemoDatePicker {
        #[cfg(target_os = "android")]
        return crate::mobile::date_picker();
        #[cfg(not(target_os = "android"))]
        ui::date_picker().accessibility_label("Due date")
    }
    "description-list" => DemoDescriptionList {
        ui::description_list()
            .child(ui::description_item().child(ui::description_term().child("Request")).child(ui::description_details().child("#1231")))
            .child(ui::description_item().child(ui::description_term().child("Status")).child(ui::description_details().child("Open")))
    }
    "dialog" => DemoDialog {
        ui::dialog().trigger(ui::button().child("Show dialog"))
            .child(ui::dialog_content()
                .child(ui::dialog_header().child(ui::dialog_title().child("Request detail"))
                    .child(ui::dialog_description().child("You can close this dialog with Escape.")))
                .child(ui::dialog_footer().child(ui::dialog_close().child("Close"))))
    }
    "dropdown-menu" => DemoDropdownMenu {
        let picked = signal("No action selected");
        view().gap_2().child(ui::dropdown_menu().trigger(ui::button().child("Open actions"))
            .child(ui::dropdown_menu_item().child("Pin").on_select(move || picked.set("Pinned")))
            .child(ui::dropdown_menu_item().child("Archive").on_select(move || picked.set("Archived"))))
            .child(text(move || picked.get()))
    }
    "empty" => DemoEmpty {
        ui::empty().child(ui::empty_header()
            .child(ui::empty_media().variant(ui::EmptyMediaVariant::Icon).child(ui::icon().name(ui::IconName::Archive)))
            .child(ui::empty_title().child("No saved reports"))
            .child(ui::empty_description().child("Saved reports appear here.")))
    }
    "field" => DemoField {
        ui::field_group().child(ui::field()
            .child(ui::field_label().child("Reference"))
            .child(ui::input().placeholder("REQ-1231").accessibility_label("Reference"))
            .child(ui::field_description().child("Use the reference from the request.")))
    }
    "file-upload" => DemoFileUpload {
        let names = signal(Vec::<String>::new());
        ui::file_upload().limit(3).max_size(Some(5 * 1024 * 1024))
            .on_files(move |files: &ui::FileUploadFiles| names.update(|names| {
                names.extend(files.files.iter().map(|file| file.name.clone()));
                names.extend(files.uris.iter().cloned());
            }))
            .child(ui::file_upload_dropzone()
                .child(ui::file_upload_title().child("Choose or drop files"))
                .child(ui::file_upload_description().child("Local preview only; nothing is uploaded.")))
            .child(text(move || names.with(|names| names.join(", "))))
    }
    "filter-chip" => DemoFilterChip {
        let active = signal(true);
        ui::popover().trigger(ui::filter_chip().label("Status")
            .value_text(move || active.get().then(|| SharedString::from("Open")))
            .on_clear(move || active.set(false)))
            .child(ui::button().on_press(move |_: &_| active.set(true)).child("Show open requests"))
    }
    "hover-card" => DemoHoverCard {
        ui::hover_card().trigger(ui::button().variant(ui::ButtonVariant::Outline).child("Preview profile"))
            .child(view().flex_row().gap_3().child(ui::avatar().name("Ada Lovelace")).child(text("Support team")))
    }
    "input" => DemoInput {
        ui::input().accessibility_label("Reference number").placeholder("REQ-1231")
    }
    "input-group" => DemoInputGroup {
        ui::input_group().child(ui::input().masked(true).accessibility_label("Example password"))
            .child(ui::input_group_addon().align(ui::InputGroupAlign::InlineEnd).child(ui::input_group_password_toggle()))
    }
    "item" => DemoItem {
        ui::item().variant(ui::ItemVariant::Outline)
            .child(ui::item_media().variant(ui::ItemMediaVariant::Icon).child(ui::icon().name(ui::IconName::User)))
            .child(ui::item_content().child(ui::item_title().child("Support team"))
                .child(ui::item_description().child("Available for new requests")))
    }
    "kbd" => DemoKbd {
        ui::kbd_group().child(ui::kbd().child(nsh_core::element::key_label("mod+k")))
    }
    "label" => DemoLabel {
        let field = component_ref::<ui::Input>();
        view().gap_2().child(ui::label().html_for(field).child("Contact name"))
            .child(ui::input().component_ref(&field).accessibility_label("Contact name"))
    }
    "number-input" => DemoNumberInput {
        ui::number_input().default_value(3.0).min(0.0).max(99.0).accessibility_label("Quantity")
    }
    "pagination" => DemoPagination {
        let current = signal(2_u32);
        ui::pagination().page(move || current.get()).total_pages(8)
            .on_change(move |page: &u32| current.set(*page)).accessibility_label("Request pages")
    }
    "popover" => DemoPopover {
        ui::popover().trigger(ui::button().child("Open popover"))
            .child(ui::popover_header().child(ui::popover_title().child("Quick note"))
                .child(ui::popover_description().child("Click outside to close.")))
            .child(ui::input().placeholder("Add a note").accessibility_label("Quick note"))
    }
    "progress" => DemoProgress {
        let done = signal(35.0_f32);
        view().gap_3().child(ui::progress().value(move || done.get()).accessibility_label("Migration progress"))
            .child(ui::button().child("Advance").on_press(move |_: &_| done.update(|value| *value = (*value + 15.0).min(100.0))))
    }
    "radio-group" => DemoRadioGroup {
        let selected = signal(Some(SharedString::from("email")));
        ui::radio_group().value(move || selected.get()).accessibility_label("Contact method")
            .on_change(move |value: &SharedString| selected.set(Some(value.clone())))
            .child(ui::radio_group_item().value("email").child(text("Email")))
            .child(ui::radio_group_item().value("phone").child(text("Phone")))
    }
    "resizable" => DemoResizable {
        ui::resizable_panel_group().app_class(Some("h-40 w-full rounded border".into()))
            .handle_thumb(true).handle_accessibility_label("Resize panes")
            .child(ui::resizable_panel().preferred_size(Some(px(160.0))).min_size(px(80.0)).child(view().p_3().child(text("Inbox"))))
            .child(ui::resizable_panel().min_size(px(80.0)).child(view().p_3().child(text("Preview"))))
    }
    "scroll-area" => DemoScrollArea {
        ui::scroll_area().app_class(Some("h-40 w-56 rounded border".into()))
            .child(view().gap_2().p_3().children((1..=24).map(|index| text(format!("Request {index}")))))
    }
    "select" => DemoSelect {
        let picked = signal(Some(SharedString::from("infra")));
        ui::select().items(team_options()).value(move || picked.get()).accessibility_label("Support team")
            .on_change(move |value: &Option<SharedString>| picked.set(value.clone()))
    }
    "selection-bar" => DemoSelectionBar {
        let count = signal(3_u32);
        view().h_40().relative().app_class("rounded border p-3")
            .child(ui::button().child("Select three rows").on_press(move |_: &_| count.set(3)))
            .child(ui::selection_bar().placement(ui::SelectionBarPlacement::Container).count(move || count.get())
                .on_clear(move || count.set(0))
                .child(ui::selection_bar_action().icon(ui::IconName::Archive).label("Archive").on_press(move |_: &_| count.set(0))))
    }
    "separator" => DemoSeparator {
        view().gap_2().child(text("Open requests")).child(ui::separator()).child(text("Resolved requests"))
    }
    "sheet" => DemoSheet {
        ui::sheet().trigger(ui::button().child("Open side pane"))
            .child(ui::sheet_content().child(ui::sheet_header().child(ui::sheet_title().child("Filters"))
                .child(ui::sheet_description().child("A panel anchored to the edge.")))
                .child(ui::sheet_footer().child(ui::sheet_close().child("Close"))))
    }
    "shimmer" => DemoShimmer {
        ui::shimmer().children("Preparing preview...")
    }
    "skeleton" => DemoSkeleton {
        view().flex_row().items_center().gap_4().child(ui::skeleton().size_12().rounded_full())
            .child(view().gap_2().child(ui::skeleton().h_4().w(px(160.0))).child(ui::skeleton().h_4().w(px(100.0))))
    }
    "slider" => DemoSlider {
        let value = signal(50.0);
        view().gap_3().child(ui::slider().value(move || Some(ui::SliderValue::Single(value.get())))
            .on_change(move |next: &ui::SliderValue| value.set(next.end())).max(100.0).step(5.0).accessibility_label("Volume"))
            .child(text(move || format!("{}%", value.get())))
    }
    "spinner" => DemoSpinner {
        view().flex_row().items_center().gap_2().child(ui::spinner().size(ui::Size::Sm)).child(text("Syncing"))
    }
    "stepper" => DemoStepper {
        let step = signal(2_u32);
        ui::stepper().step(move || step.get()).selectable(true).on_change(move |next: &u32| step.set(*next))
            .child(ui::stepper_item().step(1).child("Draft"))
            .child(ui::stepper_item().step(2).child("Review"))
            .child(ui::stepper_item().step(3).child("Send"))
    }
    "switch" => DemoSwitch {
        let on = signal(false);
        ui::switch().checked(move || on.get()).on_change(move |next: &bool| on.set(*next)).child(text("Notifications"))
    }
    "table" => DemoTable {
        ui::table().accessibility_label("Requests")
            .child(ui::table_header().child(ui::table_row().child(ui::table_head().child("ID")).child(ui::table_head().child("State"))))
            .child(ui::table_body()
                .child(ui::table_row().child(ui::table_cell().child("1231")).child(ui::table_cell().child("Open")))
                .child(ui::table_row().child(ui::table_cell().child("1230")).child(ui::table_cell().child("Resolved"))))
    }
    "tabs" => DemoTabs {
        let tab = signal(SharedString::from("inbox"));
        ui::tabs().value(move || Some(tab.get())).on_change(move |next: &SharedString| tab.set(next.clone()))
            .child(ui::tabs_list().accessibility_label("Request views").child(ui::tabs_trigger().value("inbox").child("Inbox"))
                .child(ui::tabs_trigger().value("done").child("Resolved")))
            .child(ui::tabs_content().value("inbox").child(text("Two open requests")))
            .child(ui::tabs_content().value("done").child(text("One resolved request")))
    }
    "textarea" => DemoTextarea {
        ui::textarea().placeholder("Write an internal note").accessibility_label("Internal note").max_length(200)
    }
    "time-field" => DemoTimeField {
        ui::time_field().precision(ui::TimePrecision::Minute).accessibility_label("Shift start")
    }
    "toast" => DemoToast {
        view().child(ui::toaster()).child(ui::button().child("Show toast").on_press(move |_: &_| {
            let _ = ui::toast("Report saved").kind(ui::ToastKind::Success).show();
        }))
    }
    "toggle" => DemoToggle {
        let on = signal(false);
        ui::toggle().pressed(move || on.get()).on_change(move |next: &bool| on.set(*next)).child("Bold")
    }
    "toggle-group" => DemoToggleGroup {
        let picked = signal(vec![SharedString::from("left")]);
        ui::toggle_group().value(move || Some(picked.get())).on_change(move |next: &Vec<SharedString>| picked.set(next.clone()))
            .accessibility_label("Text alignment").child(ui::toggle_group_item().value("left").child("Left"))
            .child(ui::toggle_group_item().value("center").child("Center"))
            .child(ui::toggle_group_item().value("right").child("Right"))
    }
    "tooltip" => DemoTooltip {
        view().tooltip(ui::tooltip().child("Opens the archive"))
            .child(ui::button().variant(ui::ButtonVariant::Outline).child("Hover or focus"))
    }
    "tree" => DemoTree {
        ui::tree().app_class(Some("h-44 w-full".into())).accessibility_label("Project files")
            .items(vec![ui::TreeItem::new("reports", "Reports")
                .child(ui::TreeItem::new("week", "Weekly report")), ui::TreeItem::new("readme", "README.md")])
            .default_expanded(vec![SharedString::from("reports")])
    }
}

fn team_options() -> Vec<ui::SelectItem> {
    vec![
        ui::SelectItem::new("infra", "Infrastructure"),
        ui::SelectItem::new("support", "Support"),
        ui::SelectItem::new("ops", "Operations"),
    ]
}
