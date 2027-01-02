use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use interruptible::InterruptSignal;
use peace_cmd_model::CmdExecutionId;
use peace_flow_model::FlowId;
use tokio::sync::mpsc;

use peace_webi_model::{FlowOutcomeDiagrams, FlowProgressDiagrams};

/// The shared memory to write to to communicate between the `CmdExecution`s and
/// `leptos`.
#[derive(Clone, Debug, Default)]
pub struct CmdExecToLeptosCtx {
    /// The example progress `InputDiagram` for all `CmdExecution`s.
    ///
    /// Shared memory for `Map<CmdExecutionId, FlowDiagram>`.
    pub flow_progress_example_diagrams: FlowProgressDiagrams<FlowId>,
    /// The actual progress `InputDiagram` for all `CmdExecution`s.
    ///
    /// Shared memory for `Map<CmdExecutionId, FlowDiagram>`.
    pub flow_progress_actual_diagrams: FlowProgressDiagrams<CmdExecutionId>,
    /// The example outcome `InputDiagram` for all `CmdExecution`s.
    ///
    /// Shared memory for `Map<CmdExecutionId, FlowDiagram>`.
    pub flow_outcome_example_diagrams: FlowOutcomeDiagrams<FlowId>,
    /// The actual outcome `InputDiagram` for all `CmdExecution`s.
    ///
    /// Shared memory for `Map<CmdExecutionId, FlowDiagram>`.
    pub flow_outcome_actual_diagrams: FlowOutcomeDiagrams<CmdExecutionId>,
    /// The interrupt channel sender for each `CmdExecution`.
    pub cmd_exec_interrupt_txs: HashMap<CmdExecutionId, mpsc::Sender<InterruptSignal>>,
    /// The `cmd_execution_id` of the active `CmdExecution`.
    ///
    /// # Design
    ///
    /// This should go away, and instead be a value returned to the client and
    /// stored in the URL.
    pub cmd_execution_id: Arc<Mutex<Option<CmdExecutionId>>>,
}

impl CmdExecToLeptosCtx {
    /// Returns a new `CmdExecToLeptosCtx`.
    pub fn new(
        flow_progress_example_diagrams: FlowProgressDiagrams<FlowId>,
        flow_progress_actual_diagrams: FlowProgressDiagrams<CmdExecutionId>,
        flow_outcome_example_diagrams: FlowOutcomeDiagrams<FlowId>,
        flow_outcome_actual_diagrams: FlowOutcomeDiagrams<CmdExecutionId>,
        cmd_exec_interrupt_txs: HashMap<CmdExecutionId, mpsc::Sender<InterruptSignal>>,
        cmd_execution_id: Arc<Mutex<Option<CmdExecutionId>>>,
    ) -> Self {
        Self {
            flow_progress_example_diagrams,
            flow_progress_actual_diagrams,
            flow_outcome_example_diagrams,
            flow_outcome_actual_diagrams,
            cmd_exec_interrupt_txs,
            cmd_execution_id,
        }
    }
}
