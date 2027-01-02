//! Web interface data types for the peace automation framework.

pub use crate::{
    flow_diagram::FlowDiagram, flow_diagrams::FlowDiagrams,
    flow_outcome_diagrams::FlowOutcomeDiagrams, flow_progress_diagrams::FlowProgressDiagrams,
    flow_svg_revisions::FlowSvgRevisions, flow_svgs::FlowSvgs,
    outcome_diagram_variant::OutcomeDiagramVariant,
    progress_diagram_variant::ProgressDiagramVariant, web_ui_update::WebUiUpdate,
    webi_error::WebiError,
};

mod flow_diagram;
mod flow_diagrams;
mod flow_outcome_diagrams;
mod flow_progress_diagrams;
mod flow_svg_revisions;
mod flow_svgs;
mod outcome_diagram_variant;
mod progress_diagram_variant;
mod web_ui_update;
mod webi_error;
