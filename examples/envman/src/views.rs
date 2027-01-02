//! Components that are rendered for each [`Route`].
//!
//! [`Route`]: crate::route::Route

pub use self::{home::Home, path_not_found::PathNotFound};

mod home;
mod path_not_found;
