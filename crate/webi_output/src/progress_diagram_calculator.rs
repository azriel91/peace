use std::collections::HashMap;

use disposition_input_model::InputDiagram;
use peace_flow_rt::Flow;
use peace_item_model::ItemId;
use peace_progress_model::ProgressStatus;

/// Calculates the actual `InputDiagram` for a flow's progress.
#[derive(Debug)]
pub struct ProgressDiagramCalculator;

impl ProgressDiagramCalculator {
    /// Returns the calculated `InputDiagram`.
    pub fn calculate<E>(
        flow: &Flow<E>,
        item_progress_statuses: &HashMap<ItemId, ProgressStatus>,
    ) -> InputDiagram<'static>
    where
        E: 'static,
    {
        let flow_spec_info = flow.flow_spec_info();
        flow_spec_info.to_progress_input_diagram_with_statuses(item_progress_statuses)
    }
}
