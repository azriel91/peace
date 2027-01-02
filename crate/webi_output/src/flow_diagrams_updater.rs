use std::{
    hash::Hash,
    sync::atomic::{AtomicU64, Ordering},
};

use disposition_input_ir_model::EdgeAnimationActive;
use disposition_input_ir_rt::DiagramGenerator;
use disposition_input_model::InputDiagram;
use peace_webi_model::{FlowDiagram, FlowDiagrams};

/// Revision of the next diagram to be rendered.
static REVISION_NEXT: AtomicU64 = AtomicU64::new(1);

/// Renders `InputDiagram`s to SVG, and stores them in [`FlowDiagrams`].
#[derive(Debug)]
pub(crate) struct FlowDiagramsUpdater;

impl FlowDiagramsUpdater {
    /// Stores the diagram for the given key, if the `InputDiagram` has changed.
    pub(crate) fn flow_diagram_update<K>(
        flow_diagrams: &FlowDiagrams<K>,
        key: K,
        input_diagram: InputDiagram<'static>,
    ) where
        K: Eq + Hash,
    {
        let unchanged = flow_diagrams.lock().ok().is_some_and(|flow_diagrams| {
            flow_diagrams
                .get(&key)
                .is_some_and(|flow_diagram| flow_diagram.input_diagram == input_diagram)
        });
        if unchanged {
            return;
        }

        let edge_animation_active = EdgeAnimationActive::OnProcessStepFocus;
        let svg = match DiagramGenerator::generate(&input_diagram, edge_animation_active) {
            Ok(diagram_generated) => diagram_generated.svg,
            Err(error) => {
                eprintln!("Failed to generate diagram: {error}");
                String::new()
            }
        };
        let revision = REVISION_NEXT.fetch_add(1, Ordering::Relaxed);
        let flow_diagram = FlowDiagram {
            input_diagram,
            svg,
            revision,
        };

        if let Ok(mut flow_diagrams) = flow_diagrams.lock() {
            flow_diagrams.insert(key, flow_diagram);
        }
    }
}
