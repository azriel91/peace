use serde::{Deserialize, Serialize};

/// Revisions of a flow's progress and outcome diagrams.
///
/// A web page sends the revisions of the SVGs that it displays, so that the
/// server only sends SVGs that are different.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowSvgRevisions {
    /// Revision of the progress diagram, e.g. `3`.
    pub progress: u64,
    /// Revision of the outcome diagram, e.g. `4`.
    pub outcome: u64,
}
