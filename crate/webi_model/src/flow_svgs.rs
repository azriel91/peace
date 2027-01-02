use serde::{Deserialize, Serialize};

use crate::FlowSvgRevisions;

/// SVG markup of a flow's progress and outcome diagrams.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowSvgs {
    /// SVG markup of the progress diagram, e.g. `"<svg ..>..</svg>"`.
    pub progress_svg: String,
    /// SVG markup of the outcome diagram, e.g. `"<svg ..>..</svg>"`.
    pub outcome_svg: String,
    /// Revisions of the diagrams that the SVGs are rendered from.
    pub revisions: FlowSvgRevisions,
}
