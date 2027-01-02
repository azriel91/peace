use serde::{Deserialize, Serialize};

use crate::{ProgressDelta, ProgressLimit};

use super::ProgressComplete;

/// Progress update for a single progress tracker.
///
/// # Potential Future Variants
///
/// * `PendingInput`
/// * `Stall`
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressUpdate {
    /// Resets the progress tracker to the `Initialized` state.
    Reset,
    /// Resets the progress tracker to the `ExecPending` state.
    ///
    /// This is similar to `Reset`, but the progress bar is not styled as
    /// disabled.
    ResetToPending,
    /// Sets the progress tracker as `Queued`, meaning it musn't be interrupted
    /// as it is essentially `Running`
    Queued,
    /// `CmdExecution` has been interrupted, we should indicate this on the
    /// progress bar.
    Interrupt,
    /// Progress limit has been discovered.
    Limit(ProgressLimit),
    /// Progress units have changed.
    Delta(ProgressDelta),
    /// Execution has completed.
    Complete(ProgressComplete),
}
