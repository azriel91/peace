use std::ops::{Deref, DerefMut};

use peace_item_model::ItemId;
use peace_resource_rt::type_reg::untagged::{BoxDtDisplay, TypeReg};

/// Type registry for each item's `State`.
///
/// This is used to deserialize [`StatesCurrentFile`] and [`StatesGoalFile`].
///
/// Note: [`ParamsSpecsTypeReg`] uses [`AnySpecRtBoxed`], whereas this uses
/// [`BoxDtDisplay`].
///
/// [`AnySpecRtBoxed`]: peace_params::AnySpecRtBoxed
/// [`BoxDtDisplay`]: peace_resource_rt::type_reg::untagged::BoxDtDisplay
/// [`ParamsSpecsTypeReg`]: crate::ParamsSpecsTypeReg
/// [`Params`]: peace_cfg::Item::Params
/// [`StatesGoalFile`]: peace_resource_rt::paths::StatesGoalFile
/// [`StatesCurrentFile`]: peace_resource_rt::paths::StatesCurrentFile
#[derive(Debug, Default)]
pub struct StatesTypeReg(TypeReg<ItemId, BoxDtDisplay>);

impl StatesTypeReg {
    /// Returns new `StatesTypeReg`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Deref for StatesTypeReg {
    type Target = TypeReg<ItemId, BoxDtDisplay>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for StatesTypeReg {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
