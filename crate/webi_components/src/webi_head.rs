use dioxus::{
    document::{Link, Stylesheet},
    prelude::{component, dioxus_signals, dioxus_vdom, rsx, Element},
};

/// Adds the favicon and fonts of the web interface to the page's `<head>`.
///
/// The `WebiServer` serves these files under the `/webi` path.
#[component]
pub fn WebiHead() -> Element {
    rsx! {
        Link { rel: "shortcut icon", r#type: "image/ico", href: "/webi/favicon.ico" }
        Stylesheet { href: "/webi/fonts/fonts.css" }
    }
}
