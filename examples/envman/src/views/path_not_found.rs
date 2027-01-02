use dioxus::{
    html::p::p,
    prelude::{component, dioxus_signals, dioxus_vdom, html, rsx, Element, Props},
};

/// Page for paths that do not match any other route.
#[component]
pub fn PathNotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");

    rsx! {
        p { "Path not found: /{path}" }
    }
}
