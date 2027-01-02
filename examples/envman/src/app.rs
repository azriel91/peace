//! Top level component of the `envman` web application.

use dioxus::{
    document::{Stylesheet, Title},
    prelude::{
        asset, component, dioxus_signals, dioxus_vdom, manganis, rsx, Asset, Element, Router,
    },
};
use peace::webi_components::WebiHead;

use crate::route::Route;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

/// Top level component of the `envman` web application.
#[component]
pub fn App() -> Element {
    rsx! {
        Title { "envman \u{2022} peace" }
        WebiHead {}
        Stylesheet { href: TAILWIND_CSS }

        // `Router` renders the `Route` enum defined in `route.rs`.
        Router::<Route> {}
    }
}
