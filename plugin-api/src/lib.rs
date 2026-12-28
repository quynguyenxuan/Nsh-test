use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod demo_catalog;
pub mod ui;

pub const ABI_VERSION: u32 = 1;
pub const MAX_MESSAGE: usize = 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frame {
    pub page: String,
    pub state: Value,
    pub event: Option<Event>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reply {
    pub state: Value,
    pub view: Node,
    pub open: Option<String>,
}

impl Reply {
    pub fn new(state: impl Serialize, view: impl Into<Node>) -> Self {
        Self {
            state: serde_json::to_value(state).expect("extension state is serializable"),
            view: view.into(),
            open: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Node {
    Layout {
        class: String,
        children: Vec<Node>,
    },
    Scroll {
        class: String,
        children: Vec<Node>,
    },
    Text {
        class: String,
        value: String,
    },
    Button {
        class: String,
        label: String,
        action: String,
    },
    Input {
        class: String,
        label: String,
        placeholder: String,
        value: String,
        action: String,
    },
    Select {
        class: String,
        label: String,
        value: String,
        options: Vec<Choice>,
        action: String,
    },
    Menu {
        class: String,
        label: String,
        options: Vec<Choice>,
    },
    Dialog {
        title: String,
        description: String,
        close_label: String,
        close_action: String,
        children: Vec<Node>,
    },
    UiDemo {
        id: String,
    },
    Page,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

impl Choice {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod guest {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    pub fn input(len: u32) -> u32 {
        if len as usize > MAX_MESSAGE {
            return 0;
        }
        INPUT.with_borrow_mut(|bytes| {
            bytes.resize(len as usize, 0);
            bytes.as_mut_ptr() as u32
        })
    }

    pub fn run(extension: fn(Frame) -> Reply) -> u64 {
        let Ok(frame) = INPUT.with_borrow(|bytes| serde_json::from_slice(bytes)) else {
            return 0;
        };
        let Ok(response) = serde_json::to_vec(&extension(frame)) else {
            return 0;
        };
        if response.len() > MAX_MESSAGE {
            return 0;
        }
        OUTPUT.with_borrow_mut(|bytes| {
            *bytes = response;
            ((bytes.len() as u64) << 32) | bytes.as_ptr() as u64
        })
    }
}

#[macro_export]
macro_rules! export_extension {
    ($extension:path) => {
        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        extern "C" fn extension_abi_version() -> u32 {
            $crate::ABI_VERSION
        }
        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        extern "C" fn extension_input(len: u32) -> u32 {
            $crate::guest::input(len)
        }
        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        extern "C" fn extension_run() -> u64 {
            $crate::guest::run($extension)
        }
        fn main() {}
    };
}
