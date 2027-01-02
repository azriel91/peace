use serde::{Deserialize, Serialize};

use crate::{ItemInteractionsCurrent, ItemInteractionsExample};

/// [`ItemInteraction`]s constructed from parameters derived from at least some
/// example state.
///
/// [`ItemInteraction`]: crate::ItemInteraction
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemInteractionsCurrentOrExample {
    /// [`ItemInteraction`]s constructed from parameters derived from fully
    /// known state.
    ///
    /// [`ItemInteraction`]: crate::ItemInteraction
    Current(ItemInteractionsCurrent),
    /// [`ItemInteraction`]s constructed from parameters derived from at least
    /// some example state.
    ///
    /// [`ItemInteraction`]: crate::ItemInteraction
    Example(ItemInteractionsExample),
}

impl From<ItemInteractionsCurrent> for ItemInteractionsCurrentOrExample {
    fn from(item_interactions_current: ItemInteractionsCurrent) -> Self {
        Self::Current(item_interactions_current)
    }
}

impl From<ItemInteractionsExample> for ItemInteractionsCurrentOrExample {
    fn from(item_interactions_example: ItemInteractionsExample) -> Self {
        Self::Example(item_interactions_example)
    }
}
