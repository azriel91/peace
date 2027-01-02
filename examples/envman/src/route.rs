//! Routes of the `envman` web application.

// The `Routable` derive generates unreachable code for catch-all routes, and an
// `allow` on the enum does not apply to the generated code.
#![allow(unreachable_code)]

use dioxus::{
    prelude::{dioxus_router, dioxus_signals, dioxus_vdom, rsx, VNode},
    router::Routable,
};

use crate::views::{Home, PathNotFound};

/// URL paths of the `envman` web application.
#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    /// Page that shows the environment, and deploys / cleans it.
    #[route("/")]
    Home,
    /// Page for paths that do not match any other route.
    #[route("/:..segments")]
    PathNotFound {
        /// Segments of the requested path, e.g. `["abc", "def"]`.
        segments: Vec<String>,
    },
}
