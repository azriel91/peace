use serde::{Deserialize, Serialize};

/// A low-resolution representation of the state of an [`ItemLocation`].
///
/// Combined with [`ProgressStatus`], [`ItemLocationStateInProgress`] can be
/// computed, to determine how an [`ItemLocation`] should be rendered.
///
/// [`ItemLocation`]: https://docs.rs/peace_item_interaction_model/latest/peace_item_interaction_model/struct.ItemLocation.html
/// [`ItemLocationStateInProgress`]: https://docs.rs/peace_item_interaction_model/latest/peace_item_interaction_model/enum.ItemLocationStateInProgress.html
/// [`ProgressStatus`]: crate::ProgressStatus
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemLocationState {
    /// [`ItemLocation`] does not exist.
    ///
    /// This means it should be rendered invisible / low opacity.
    ///
    /// [`ItemLocation`]: https://docs.rs/peace_item_interaction_model/latest/peace_item_interaction_model/struct.ItemLocation.html
    NotExists,
    /// [`ItemLocation`] exists.
    ///
    /// This means it should be rendered with full opacity.
    ///
    /// [`ItemLocation`]: https://docs.rs/peace_item_interaction_model/latest/peace_item_interaction_model/struct.ItemLocation.html
    Exists,
}
