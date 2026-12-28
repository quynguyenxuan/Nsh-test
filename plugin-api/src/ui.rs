//! Rust builders for UI rendered by the NSH host.

use crate::Node;

pub struct Element<T> {
    class: String,
    props: T,
}

impl<T> Element<T> {
    fn new(props: T) -> Self {
        Self {
            class: String::new(),
            props,
        }
    }

    pub fn app_class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    pub fn build(self) -> Node
    where
        Self: Into<Node>,
    {
        self.into()
    }
}

pub struct Container {
    scroll: bool,
    children: Vec<Node>,
}

pub fn view() -> Element<Container> {
    Element::new(Container {
        scroll: false,
        children: Vec::new(),
    })
}

pub fn scroll() -> Element<Container> {
    Element::new(Container {
        scroll: true,
        children: Vec::new(),
    })
}

impl Element<Container> {
    pub fn child(mut self, child: impl Into<Node>) -> Self {
        self.props.children.push(child.into());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Node>) -> Self {
        self.props.children.extend(children);
        self
    }
}

impl From<Element<Container>> for Node {
    fn from(Element { class, props }: Element<Container>) -> Self {
        let Container { scroll, children } = props;
        if scroll {
            Self::Scroll { class, children }
        } else {
            Self::Layout { class, children }
        }
    }
}

pub struct Text(String);

pub fn text(value: impl Into<String>) -> Element<Text> {
    Element::new(Text(value.into()))
}

impl From<Element<Text>> for Node {
    fn from(Element { class, props }: Element<Text>) -> Self {
        Self::Text {
            class,
            value: props.0,
        }
    }
}

pub struct Button {
    label: String,
    action: String,
}

pub fn button() -> Element<Button> {
    Element::new(Button {
        label: String::new(),
        action: String::new(),
    })
}

impl Element<Button> {
    pub fn child(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    pub fn on_press(mut self, action: impl Into<String>) -> Self {
        self.props.action = action.into();
        self
    }
}

impl From<Element<Button>> for Node {
    fn from(Element { class, props }: Element<Button>) -> Self {
        let Button { label, action } = props;
        Self::Button {
            class,
            label,
            action,
        }
    }
}

#[derive(Default)]
pub struct Input {
    label: String,
    placeholder: String,
    value: String,
    action: String,
}

pub fn input() -> Element<Input> {
    Element::new(Input::default())
}

impl Element<Input> {
    pub fn accessibility_label(mut self, label: impl Into<String>) -> Self {
        self.props.label = label.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.props.placeholder = placeholder.into();
        self
    }

    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.props.value = value.into();
        self
    }

    pub fn on_submit(mut self, action: impl Into<String>) -> Self {
        self.props.action = action.into();
        self
    }
}

impl From<Element<Input>> for Node {
    fn from(Element { class, props }: Element<Input>) -> Self {
        let Input {
            label,
            placeholder,
            value,
            action,
        } = props;
        Self::Input {
            class,
            label,
            placeholder,
            value,
            action,
        }
    }
}

pub fn page_slot() -> Node {
    Node::Page
}
