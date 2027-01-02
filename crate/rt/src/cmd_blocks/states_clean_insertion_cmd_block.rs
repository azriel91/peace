use std::{fmt::Debug, marker::PhantomData};

use futures::FutureExt;
use peace_cmd_ctx::{CmdCtxSpsfFields, CmdCtxTypes};
use peace_cmd_model::CmdBlockOutcome;
use peace_cmd_rt::{async_trait, CmdBlock};
use peace_resource_rt::{
    internal::StatesMut,
    resources::ts::SetUp,
    states::{ts::Clean, StatesClean},
    ResourceFetchError, Resources,
};
use peace_rt_model::fn_graph::StreamOpts;
use peace_rt_model_core::IndexMap;

cfg_if::cfg_if! {
    if #[cfg(feature = "output_progress")] {
        use peace_progress_model::{CmdBlockItemInteractionType, CmdProgressUpdate};
        use tokio::sync::mpsc::Sender;
    }
}

/// Inserts [`StatesClean`]s for each item.
///
/// This calls [`Item::state_clean`] for each item, and groups them together
/// into `StatesClean`.
///
/// [`Item::state_clean`]: peace_cfg::Item::state_clean
#[derive(Debug)]
pub struct StatesCleanInsertionCmdBlock<CmdCtxTypesT>(PhantomData<CmdCtxTypesT>);

impl<CmdCtxTypesT> StatesCleanInsertionCmdBlock<CmdCtxTypesT>
where
    CmdCtxTypesT: CmdCtxTypes,
{
    /// Returns a new `StatesCleanInsertionCmdBlock`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<CmdCtxTypesT> Default for StatesCleanInsertionCmdBlock<CmdCtxTypesT> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

#[async_trait(?Send)]
impl<CmdCtxTypesT> CmdBlock for StatesCleanInsertionCmdBlock<CmdCtxTypesT>
where
    CmdCtxTypesT: CmdCtxTypes,
{
    type CmdCtxTypes = CmdCtxTypesT;
    type InputT = ();
    type Outcome = StatesClean;

    #[cfg(feature = "output_progress")]
    fn cmd_block_item_interaction_type(&self) -> CmdBlockItemInteractionType {
        CmdBlockItemInteractionType::Local
    }

    fn input_fetch(&self, _resources: &mut Resources<SetUp>) -> Result<(), ResourceFetchError> {
        Ok(())
    }

    fn input_type_names(&self) -> Vec<String> {
        vec![]
    }

    async fn exec(
        &self,
        _input: Self::InputT,
        cmd_ctx_spsf_fields: &mut CmdCtxSpsfFields<'_, Self::CmdCtxTypes>,
        #[cfg(feature = "output_progress")] _progress_tx: &Sender<CmdProgressUpdate>,
    ) -> Result<
        CmdBlockOutcome<Self::Outcome, <Self::CmdCtxTypes as CmdCtxTypes>::AppError>,
        <Self::CmdCtxTypes as CmdCtxTypes>::AppError,
    > {
        let CmdCtxSpsfFields {
            interruptibility_state,
            flow,
            params_specs,
            mapping_fn_reg,
            resources,
            ..
        } = cmd_ctx_spsf_fields;

        let params_specs = &*params_specs;
        let mapping_fn_reg = &*mapping_fn_reg;
        let resources = &*resources;
        let (stream_outcome, errors) = flow
            .graph()
            .fold_async_with(
                (StatesMut::<Clean>::new(), IndexMap::new()),
                StreamOpts::new()
                    .interruptibility_state(interruptibility_state.reborrow())
                    .interrupted_next_item_include(false),
                |(mut states_clean_mut, mut errors), item_rt| {
                    async move {
                        let item_id = item_rt.id().clone();
                        let state_clean_boxed_result = item_rt
                            .state_clean(params_specs, mapping_fn_reg, resources)
                            .await;

                        match state_clean_boxed_result {
                            Ok(state_clean_boxed) => {
                                states_clean_mut.insert_raw(item_id, state_clean_boxed);
                            }
                            Err(error) => {
                                errors.insert(item_id, error);
                            }
                        }

                        (states_clean_mut, errors)
                    }
                    .boxed_local()
                },
            )
            .await
            .replace_with(std::convert::identity);

        let stream_outcome = stream_outcome.map(StatesClean::from);

        Ok(CmdBlockOutcome::ItemWise {
            stream_outcome,
            errors,
        })
    }
}
