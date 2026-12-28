use std::{fmt::Write as _, path::PathBuf};

use axum::{
    extract::State,
    http::{StatusCode, header},
    response::{Html, IntoResponse},
};
use plugin_api::{Frame, Node};

pub async fn messages(
    State(web_dir): State<PathBuf>,
) -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    let template = tokio::fs::read_to_string(web_dir.join("index.html"))
        .await
        .map_err(|_| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Web package is unavailable",
            )
        })?;
    let Some((head, body)) = template.split_once("</head>") else {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, "Invalid web package"));
    };
    let Some((before_app, after_app)) = body.split_once("<div id=\"app\"></div>") else {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            "Missing application mount point",
        ));
    };
    let frame = Frame {
        page: "messages".into(),
        state: Default::default(),
        event: None,
    };
    let shell = netcare_ext_shell::render(frame.clone()).view;
    let page = netcare_ext_messages::render(frame).view;

    let mut html = String::with_capacity(template.len() + 24_000);
    html.push_str(head);
    html.push_str("<style>");
    html.push_str(include_str!("ssr.css"));
    html.push_str("</style></head>");
    html.push_str(before_app);
    html.push_str("<div id=\"app\"></div><main id=\"ssr\" aria-label=\"NetCare AI\">");
    render(&mut html, &shell, Some(&page));
    html.push_str("</main>");
    html.push_str(after_app);
    Ok(([(header::CACHE_CONTROL, "no-cache")], Html(html)))
}

fn render(html: &mut String, node: &Node, page: Option<&Node>) {
    match node {
        Node::Layout { class, children } | Node::Scroll { class, children } => {
            let kind = if matches!(node, Node::Scroll { .. }) {
                "ssr-scroll"
            } else {
                "ssr-view"
            };
            start(html, "div", kind, class);
            html.push('>');
            for child in children {
                render(html, child, page);
            }
            html.push_str("</div>");
        }
        Node::Text { class, value } => {
            start(html, "span", "ssr-text", class);
            html.push('>');
            escape(html, value);
            html.push_str("</span>");
        }
        Node::Button { class, label, .. } => {
            start(html, "button", "ssr-button", class);
            html.push_str(" type=\"button\" disabled>");
            escape(html, label);
            html.push_str("</button>");
        }
        Node::Input {
            class,
            label,
            placeholder,
            value,
            ..
        } => {
            start(html, "input", "ssr-input", class);
            for (key, content) in [
                ("aria-label", label),
                ("placeholder", placeholder),
                ("value", value),
            ] {
                let _ = write!(html, " {key}=\"");
                escape(html, content);
                html.push('"');
            }
            html.push_str(" disabled>");
        }
        Node::Select {
            class,
            label,
            value,
            options,
            ..
        } => {
            start(html, "select", "ssr-input", class);
            html.push_str(" aria-label=\"");
            escape(html, label);
            html.push_str("\" disabled>");
            for option in options {
                html.push_str(if option.value == *value {
                    "<option selected>"
                } else {
                    "<option>"
                });
                escape(html, &option.label);
                html.push_str("</option>");
            }
            html.push_str("</select>");
        }
        Node::Menu { class, label, .. } => {
            start(html, "button", "ssr-button", class);
            html.push_str(" type=\"button\" disabled>");
            escape(html, label);
            html.push_str("</button>");
        }
        Node::Dialog { .. } | Node::UiDemo { .. } => {}
        Node::Page => {
            if let Some(page) = page {
                render(html, page, None);
            }
        }
    }
}

fn start(html: &mut String, tag: &str, kind: &str, class: &str) {
    let _ = write!(html, "<{tag} class=\"{kind} ");
    escape(html, class);
    html.push('"');
    // Preserve the demo's arbitrary palette colors without accepting other CSS values.
    let mut colors = class
        .split_ascii_whitespace()
        .filter_map(|token| {
            let (property, color) = token.split_once("-[#")?;
            let color = color.strip_suffix(']')?;
            if color.len() != 6 || !color.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            let property = match property {
                "bg" => "background-color",
                "text" => "color",
                "border" => "border-color",
                _ => return None,
            };
            Some((property, color))
        })
        .peekable();
    if colors.peek().is_some() {
        html.push_str(" style=\"");
        for (property, color) in colors {
            let _ = write!(html, "{property}:#{color};");
        }
        html.push('"');
    }
}

fn escape(html: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            '\'' => html.push_str("&#39;"),
            _ => html.push(ch),
        }
    }
}
