use netcare_ui_host::demo::*;
use netcare_ui_host::{RequestDialog, RequestMenu, RequestSelect};
use nsh_core::prelude::*;

#[cfg(target_arch = "wasm32")]
mod runtime;

#[native_module("netcare/web")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
    registry.register::<RequestDialog>();
    registry.register::<RequestMenu>();
    registry.register::<RequestSelect>();
    registry.register::<DemoAccordion>();
    registry.register::<DemoAlert>();
    registry.register::<DemoAlertDialog>();
    registry.register::<DemoAvatar>();
    registry.register::<DemoBadge>();
    registry.register::<DemoBreadcrumb>();
    registry.register::<DemoButton>();
    registry.register::<DemoButtonGroup>();
    registry.register::<DemoCalendar>();
    registry.register::<DemoCard>();
    registry.register::<DemoCheckbox>();
    registry.register::<DemoCombobox>();
    registry.register::<DemoCommand>();
    registry.register::<DemoContextMenu>();
    registry.register::<DemoDataTable>();
    registry.register::<DemoDatePicker>();
    registry.register::<DemoDescriptionList>();
    registry.register::<DemoDialog>();
    registry.register::<DemoDropdownMenu>();
    registry.register::<DemoEmpty>();
    registry.register::<DemoField>();
    registry.register::<DemoFileUpload>();
    registry.register::<DemoFilterChip>();
    registry.register::<DemoHoverCard>();
    registry.register::<DemoInput>();
    registry.register::<DemoInputGroup>();
    registry.register::<DemoItem>();
    registry.register::<DemoKbd>();
    registry.register::<DemoLabel>();
    registry.register::<DemoNumberInput>();
    registry.register::<DemoPagination>();
    registry.register::<DemoPopover>();
    registry.register::<DemoProgress>();
    registry.register::<DemoRadioGroup>();
    registry.register::<DemoResizable>();
    registry.register::<DemoScrollArea>();
    registry.register::<DemoSelect>();
    registry.register::<DemoSelectionBar>();
    registry.register::<DemoSeparator>();
    registry.register::<DemoSheet>();
    registry.register::<DemoShimmer>();
    registry.register::<DemoSkeleton>();
    registry.register::<DemoSlider>();
    registry.register::<DemoSpinner>();
    registry.register::<DemoStepper>();
    registry.register::<DemoSwitch>();
    registry.register::<DemoTable>();
    registry.register::<DemoTabs>();
    registry.register::<DemoTextarea>();
    registry.register::<DemoTimeField>();
    registry.register::<DemoToast>();
    registry.register::<DemoToggle>();
    registry.register::<DemoToggleGroup>();
    registry.register::<DemoTooltip>();
    registry.register::<DemoTree>();
}

#[component]
pub fn App() -> impl IntoElement {
    const SHELL: &str = "shell";
    const START: &str = "messages";
    #[cfg(target_arch = "wasm32")]
    let start = match web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .as_deref()
    {
        Some("/demoui") => "demoui",
        _ => START,
    };
    #[cfg(not(target_arch = "wasm32"))]
    let start = START;
    #[cfg(target_arch = "wasm32")]
    let runtime: Result<Box<dyn netcare_ui_host::Runtime>, String> =
        runtime::BrowserRuntime::new([SHELL, start])
            .map(|runtime| Box::new(runtime) as Box<dyn netcare_ui_host::Runtime>);
    #[cfg(not(target_arch = "wasm32"))]
    let runtime = Err("This app requires the browser runtime".into());
    netcare_ui_host::mount(runtime, SHELL, start)
}
