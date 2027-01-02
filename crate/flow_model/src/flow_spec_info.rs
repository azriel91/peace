use disposition_input_model::{
    edge::{EdgeGroup, EdgeKind},
    theme::{CssClassPartials, IdOrDefaults, StyleAlias},
    thing::{ThingDependencies, ThingHierarchy, ThingId},
    InputDiagram,
};
use disposition_model_common::{edge::EdgeGroupId, Id};
use fn_graph::{daggy::Walker, Edge, GraphInfo};
use serde::{Deserialize, Serialize};

use crate::{FlowId, ItemSpecInfo};

cfg_if::cfg_if! {
    if #[cfg(feature = "output_progress")] {
        use std::collections::HashMap;

        use disposition_input_model::theme::ThemeAttr;
        use disposition_model_common::theme::Css;
        use peace_item_model::ItemId;
        use peace_progress_model::{ProgressComplete, ProgressStatus};
    }
}

/// Keyframes for the outline of an item that is executing.
#[cfg(feature = "output_progress")]
const CSS_PROGRESS_KEYFRAMES: &str = r#"
@keyframes progress-stroke-dashoffset-move {
  0%   { stroke-dashoffset: 30; }
  100% { stroke-dashoffset: 0; }
}
"#;

/// Serializable representation of how a [`Flow`] is configured.
///
/// [`Flow`]: https://docs.rs/peace_rt_model/latest/peace_rt_model/struct.Flow.html
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct FlowSpecInfo {
    /// ID of the flow.
    pub flow_id: FlowId,
    /// Serialized representation of the flow graph.
    pub graph_info: GraphInfo<ItemSpecInfo>,
}

impl FlowSpecInfo {
    /// Returns a new `FlowSpecInfo`.
    pub fn new(flow_id: FlowId, graph_info: GraphInfo<ItemSpecInfo>) -> Self {
        Self {
            flow_id,
            graph_info,
        }
    }

    /// Returns an [`InputDiagram`] that represents the progress of the flow's
    /// execution.
    pub fn to_progress_input_diagram(&self) -> InputDiagram<'static> {
        self.to_progress_input_diagram_internal(
            #[cfg(feature = "output_progress")]
            &HashMap::new(),
        )
    }

    /// Returns an [`InputDiagram`] that represents the progress of the flow's
    /// execution, with each item styled by its progress status.
    #[cfg(feature = "output_progress")]
    pub fn to_progress_input_diagram_with_statuses(
        &self,
        item_progress_statuses: &HashMap<ItemId, ProgressStatus>,
    ) -> InputDiagram<'static> {
        self.to_progress_input_diagram_internal(item_progress_statuses)
    }

    fn to_progress_input_diagram_internal(
        &self,
        #[cfg(feature = "output_progress")] item_progress_statuses: &HashMap<
            ItemId,
            ProgressStatus,
        >,
    ) -> InputDiagram<'static> {
        let graph_info = &self.graph_info;
        let mut input_diagram = InputDiagram::new();

        graph_info
            .iter_insertion_with_indices()
            .for_each(|(_node_index, item_spec_info)| {
                let thing_id = item_spec_info_to_thing_id(item_spec_info);
                // Progress nodes don't have nested nodes.
                let thing_hierarchy = ThingHierarchy::new();
                input_diagram
                    .things
                    .insert(thing_id.clone(), thing_hierarchy);

                // Note: This does not have to be the ID, it can be a human readable name.
                let thing_name = item_spec_info.item_id.to_string();
                input_diagram
                    .thing_names
                    .insert(thing_id.clone(), thing_name);

                // Every item is rendered as a circle.
                let mut css_class_partials = CssClassPartials::new();
                css_class_partials
                    .style_aliases_applied
                    .push(StyleAlias::CircleMd);

                #[cfg(feature = "output_progress")]
                if let Some(progress_status) = item_progress_statuses.get(&item_spec_info.item_id) {
                    item_progress_css_class_partials_add(&mut css_class_partials, progress_status);
                }

                let id = thing_id.into_inner();
                let id_or_defaults = IdOrDefaults::Id(id);
                input_diagram
                    .theme_default
                    .base_styles
                    .insert(id_or_defaults, css_class_partials);
            });

        input_diagram.thing_dependencies = progress_thing_dependencies(graph_info);

        // The `css` of an `InputDiagram` replaces the `css` of the base diagram, so
        // the base keyframes are included.
        #[cfg(feature = "output_progress")]
        {
            let css_base = InputDiagram::base().css;
            let css_base = css_base.as_str();
            let css = format!("{css_base}{CSS_PROGRESS_KEYFRAMES}");
            input_diagram.css = Css::from_string(css);
        }

        input_diagram
    }
}

#[cfg(feature = "output_progress")]
fn item_progress_css_class_partials_add(
    css_class_partials: &mut CssClassPartials<'static>,
    progress_status: &ProgressStatus,
) {
    let mut attr_insert = |theme_attr: ThemeAttr, value: &str| {
        let value = value.to_string();
        css_class_partials.insert(theme_attr, value);
    };

    match progress_status {
        ProgressStatus::Initialized => {}
        ProgressStatus::Interrupted => {
            attr_insert(ThemeAttr::ShapeColor, "yellow");
        }
        ProgressStatus::ExecPending | ProgressStatus::Queued => {
            attr_insert(ThemeAttr::ShapeColor, "indigo");
        }
        ProgressStatus::Running => {
            attr_insert(ThemeAttr::StrokeStyle, "dashed");
            attr_insert(ThemeAttr::StrokeWidth, "2");
            attr_insert(ThemeAttr::ShapeColor, "blue");
            attr_insert(
                ThemeAttr::Animate,
                "[progress-stroke-dashoffset-move_1s_linear_infinite]",
            );
        }
        ProgressStatus::RunningStalled => {
            attr_insert(ThemeAttr::ShapeColor, "amber");
        }
        ProgressStatus::UserPending => {
            attr_insert(ThemeAttr::ShapeColor, "purple");
        }
        ProgressStatus::Complete(ProgressComplete::Success) => {
            attr_insert(ThemeAttr::ShapeColor, "green");
        }
        ProgressStatus::Complete(ProgressComplete::Fail) => {
            attr_insert(ThemeAttr::ShapeColor, "red");
        }
    }
}

/// Returns the edges between items in the graph for progress.
///
/// For progress graphs, an edge is rendered between pairs of predecessor and
/// successor items, regardless of whether their dependency is `Edge::Logic`
/// (adjacent) or `Edge::Contains` (nested).
fn progress_thing_dependencies(
    graph_info: &GraphInfo<ItemSpecInfo>,
) -> ThingDependencies<'static> {
    graph_info.iter_insertion_with_indices().fold(
        ThingDependencies::with_capacity(graph_info.node_count()),
        |mut thing_dependencies, (node_index, item_spec_info)| {
            let children = graph_info.children(node_index);
            children
                .iter(graph_info)
                .filter_map(|(edge_index, child_node_index)| {
                    // For progress graphs, child nodes that:
                    //
                    // * are contained by parents nodes
                    // * reference data from parent nodes
                    //
                    // are both represented by forward edges, since this is their sequential
                    // ordering.
                    if matches!(
                        graph_info.edge_weight(edge_index).copied(),
                        Some(Edge::Logic | Edge::Contains)
                    ) {
                        Some(child_node_index)
                    } else {
                        None
                    }
                })
                .for_each(|child_node_index| {
                    let thing_id = item_spec_info_to_thing_id(item_spec_info);
                    let child_thing_id =
                        item_spec_info_to_thing_id(&graph_info[child_node_index]);
                    let edge_group_id = format!("{thing_id}__{child_thing_id}");
                    let edge_group_id = Id::try_from(edge_group_id).expect(
                        "Expected concatenated `peace` `ItemId`s to be valid `disposition` `Id`s.",
                    );
                    let edge_group_id = EdgeGroupId::from(edge_group_id);
                    let things = vec![thing_id, child_thing_id];
                    let edge_group = EdgeGroup::new(EdgeKind::Sequence, things);
                    thing_dependencies.insert(edge_group_id, edge_group);
                });

            thing_dependencies
        },
    )
}

fn item_spec_info_to_thing_id(item_spec_info: &ItemSpecInfo) -> ThingId<'static> {
    let item_id = item_spec_info.item_id.to_string();
    let id = Id::try_from(item_id)
        .expect("Expected `peace` `ItemId`s to be valid `disposition` `Id`s.");
    ThingId::from(id)
}
