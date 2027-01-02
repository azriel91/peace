use std::collections::HashMap;

use disposition_input_model::{
    edge::{EdgeGroup, EdgeKind},
    process::{ProcessDiagram, ProcessId, ProcessStepId},
    theme::{CssClassPartials, IdOrDefaults, ThemeAttr, ThemeStyles},
    thing::{ThingHierarchy, ThingId, ThingInteractions, ThingLayoutEdges},
    InputDiagram,
};
use disposition_model_common::{
    edge::{EdgeGroupId, EdgeId},
    theme::Css,
    thing::LayoutEdge,
    Id, Set,
};
use indexmap::IndexMap;
use peace_flow_rt::Flow;
use peace_item_interaction_model::{
    ItemInteraction, ItemInteractionPull, ItemInteractionPush, ItemInteractionWithin, ItemLocation,
    ItemLocationTree, ItemLocationType, ItemLocationsAndInteractions,
};
use peace_item_model::ItemId;
use peace_params::{MappingFnReg, ParamsSpecs};
use peace_resource_rt::{resources::ts::SetUp, Resources};
use peace_webi_model::OutcomeDiagramVariant;
use smallvec::SmallVec;

#[cfg(feature = "output_progress")]
use std::{collections::HashSet, ops::ControlFlow};

#[cfg(feature = "output_progress")]
use peace_item_interaction_model::{ItemLocationState, ItemLocationStateInProgress};
#[cfg(feature = "output_progress")]
use peace_progress_model::{CmdBlockItemInteractionType, ProgressComplete, ProgressStatus};

/// Keyframes for the outline of a node that is being worked on.
const CSS_NODE_KEYFRAMES: &str = r#"
@keyframes node-stroke-dashoffset-move {
  0%   { stroke-dashoffset: 0; }
  100% { stroke-dashoffset: 30; }
}
"#;

/// Calculates the example / actual `InputDiagram` for a flow's outcome.
#[derive(Debug)]
pub struct OutcomeDiagramCalculator;

impl OutcomeDiagramCalculator {
    /// Returns the calculated `InputDiagram`.
    pub fn calculate<E>(
        flow: &Flow<E>,
        params_specs: &ParamsSpecs,
        mapping_fn_reg: &MappingFnReg,
        resources: &Resources<SetUp>,
        outcome_diagram_variant: OutcomeDiagramVariant,
    ) -> InputDiagram<'static>
    where
        E: 'static,
    {
        let item_locations_and_interactions = match &outcome_diagram_variant {
            OutcomeDiagramVariant::Example => flow.item_locations_and_interactions_example(
                params_specs,
                mapping_fn_reg,
                resources,
            ),
            OutcomeDiagramVariant::Current { .. } => flow.item_locations_and_interactions_current(
                params_specs,
                mapping_fn_reg,
                resources,
            ),
        };

        calculate_input_diagram(
            flow,
            outcome_diagram_variant,
            item_locations_and_interactions,
        )
    }
}

fn calculate_input_diagram<E>(
    flow: &Flow<E>,
    outcome_diagram_variant: OutcomeDiagramVariant,
    item_locations_and_interactions: ItemLocationsAndInteractions,
) -> InputDiagram<'static>
where
    E: 'static,
{
    let ItemLocationsAndInteractions {
        item_location_trees,
        item_to_item_interactions,
        item_location_count,
        #[cfg(feature = "output_progress")]
        item_location_to_item_id_sets,
    } = item_locations_and_interactions;

    let thing_id_mappings_and_hierarchy = thing_id_mappings_and_hierarchy(
        &item_location_trees,
        item_location_count,
        #[cfg(feature = "output_progress")]
        &item_location_to_item_id_sets,
    );
    let ThingIdMappingsAndHierarchy {
        thing_id_to_item_locations,
        mut item_location_to_thing_id_segments,
        thing_hierarchy,
        #[cfg(feature = "output_progress")]
        thing_id_to_item_id_sets,
    } = thing_id_mappings_and_hierarchy;

    let item_interactions_process_ctx = ItemInteractionsProcessCtx {
        outcome_diagram_variant: &outcome_diagram_variant,
        item_to_item_interactions: &item_to_item_interactions,
        thing_id_to_item_locations: &thing_id_to_item_locations,
        item_location_to_thing_id_segments: &mut item_location_to_thing_id_segments,
    };
    let item_interactions_processed = process_item_interactions(item_interactions_process_ctx);
    let ItemInteractionsProcessed {
        mut diagram_edges,
        item_id_to_edge_group_ids,
    } = item_interactions_processed;

    theme_styles_augment(
        &item_location_trees,
        &thing_id_to_item_locations,
        &mut diagram_edges.theme_styles,
        #[cfg(feature = "output_progress")]
        &outcome_diagram_variant,
        #[cfg(feature = "output_progress")]
        &thing_id_to_item_id_sets,
    );

    let DiagramEdges {
        thing_interactions,
        thing_layout_edges,
        theme_styles,
    } = diagram_edges;

    let mut input_diagram = InputDiagram::new();
    input_diagram.things = thing_hierarchy;
    thing_id_to_item_locations
        .iter()
        .for_each(|(thing_id, item_location)| {
            let thing_name = item_location.name().to_string();
            input_diagram
                .thing_names
                .insert(thing_id.clone(), thing_name);
        });
    input_diagram.thing_interactions = thing_interactions;
    input_diagram.thing_layout_edges = thing_layout_edges;
    input_diagram.theme_default.base_styles = theme_styles;

    // The `css` of an `InputDiagram` replaces the `css` of the base diagram, so
    // the base keyframes are included.
    let css_base = InputDiagram::base().css;
    let css_base = css_base.as_str();
    let css = format!("{css_base}{CSS_NODE_KEYFRAMES}");
    input_diagram.css = Css::from_string(css);

    if matches!(outcome_diagram_variant, OutcomeDiagramVariant::Example) {
        let (process_id, process_diagram) = process_diagram_items(flow, item_id_to_edge_group_ids);
        input_diagram.processes.insert(process_id, process_diagram);
    }

    input_diagram
}

/// Returns a process with one step per item, so that the edges of an item are
/// shown when its step is focused.
fn process_diagram_items<E>(
    flow: &Flow<E>,
    mut item_id_to_edge_group_ids: IndexMap<ItemId, Vec<EdgeGroupId<'static>>>,
) -> (ProcessId<'static>, ProcessDiagram<'static>)
where
    E: 'static,
{
    let mut process_diagram = ProcessDiagram::with_name("Items");
    let mut process_step_id_previous: Option<ProcessStepId<'static>> = None;

    flow.graph().iter_insertion().for_each(|item| {
        let item_id = item.id();
        let process_step_id = format!("proc_items_step_{item_id}");
        let process_step_id = id_new(process_step_id);
        let process_step_id = ProcessStepId::from(process_step_id);

        let step_name = item.interactions_tag_name();
        process_diagram
            .steps
            .insert(process_step_id.clone(), step_name);

        let edge_group_ids = item_id_to_edge_group_ids
            .shift_remove(item_id)
            .unwrap_or_default();
        process_diagram
            .step_thing_interactions
            .insert(process_step_id.clone(), edge_group_ids);

        // Lay the steps out one after another.
        if let Some(process_step_id_previous) = process_step_id_previous.take() {
            let mut process_step_ids_prerequisite = Set::default();
            process_step_ids_prerequisite.insert(process_step_id_previous);
            process_diagram
                .process_step_dependencies
                .insert(process_step_id.clone(), process_step_ids_prerequisite);
        }
        process_step_id_previous = Some(process_step_id);
    });

    let process_id = String::from("proc_items");
    let process_id = id_new(process_id);
    let process_id = ProcessId::from(process_id);

    (process_id, process_diagram)
}

fn id_new(id: String) -> Id<'static> {
    Id::try_from(id).expect("Expected ID made from `peace` IDs to be a valid `disposition` `Id`.")
}

/// Adds styles for nodes based on what kind of [`ItemLocation`] they represent,
/// and their progress status.
fn theme_styles_augment(
    item_location_trees: &[ItemLocationTree],
    thing_id_to_item_locations: &IndexMap<ThingId<'static>, &ItemLocation>,
    theme_styles: &mut ThemeStyles<'static>,
    #[cfg(feature = "output_progress")] outcome_diagram_variant: &OutcomeDiagramVariant,
    #[cfg(feature = "output_progress")] thing_id_to_item_id_sets: &HashMap<
        ThingId<'static>,
        HashSet<&ItemId>,
    >,
) {
    // Use light styling for `ItemLocationType::Group` nodes.
    let mut css_class_partials_light = CssClassPartials::with_capacity(10);
    css_class_partials_light.insert(ThemeAttr::StrokeStyle, "dotted".to_string());
    css_class_partials_light.insert(ThemeAttr::StrokeShadeNormal, "300".to_string());
    css_class_partials_light.insert(ThemeAttr::StrokeShadeHover, "300".to_string());
    css_class_partials_light.insert(ThemeAttr::StrokeShadeFocus, "400".to_string());
    css_class_partials_light.insert(ThemeAttr::StrokeShadeActive, "500".to_string());
    css_class_partials_light.insert(ThemeAttr::FillShadeNormal, "50".to_string());
    css_class_partials_light.insert(ThemeAttr::FillShadeHover, "50".to_string());
    css_class_partials_light.insert(ThemeAttr::FillShadeFocus, "100".to_string());
    css_class_partials_light.insert(ThemeAttr::FillShadeActive, "200".to_string());

    thing_id_to_item_locations
        .iter()
        .for_each(|(thing_id, item_location)| {
            let css_class_partials = match item_location.r#type() {
                ItemLocationType::Host => {
                    // Specially colour some known hosts.
                    match item_location.name() {
                        ItemLocation::LOCALHOST => {
                            let mut css_class_partials = css_class_partials_light.clone();
                            css_class_partials.insert(ThemeAttr::ShapeColor, "blue".to_string());

                            Some(css_class_partials)
                        }
                        "github.com" => {
                            let mut css_class_partials = css_class_partials_light.clone();
                            css_class_partials.insert(ThemeAttr::ShapeColor, "purple".to_string());

                            Some(css_class_partials)
                        }
                        _ => {
                            // Not all hosts should be styled light -- only the
                            // ones that are top level. i.e. if the host is
                            // inside a group, then it should likely be
                            // styled darker.
                            if item_location_trees
                                .iter()
                                .map(ItemLocationTree::item_location)
                                .any(|item_location_top_level| {
                                    item_location_top_level == *item_location
                                })
                            {
                                Some(css_class_partials_light.clone())
                            } else {
                                None
                            }
                        }
                    }
                }
                ItemLocationType::Group => Some(css_class_partials_light.clone()),
                ItemLocationType::Path => {
                    #[cfg(not(feature = "output_progress"))]
                    {
                        None
                    }

                    #[cfg(feature = "output_progress")]
                    {
                        if let OutcomeDiagramVariant::Current {
                            cmd_block_item_interaction_type,
                            item_location_states,
                            item_progress_statuses,
                        } = outcome_diagram_variant
                        {
                            let cmd_block_item_interaction_type = *cmd_block_item_interaction_type;
                            // 1. For each of the item IDs that referred to this
                            //    node
                            thing_id_to_item_id_sets
                                .get(thing_id)
                                // 2. Look up their statuses
                                .and_then(|referrer_item_ids| {
                                    // When we have multiple referrers referring
                                    // to the same item location, we need to
                                    // prioritize `ItemLocationState::Exists`
                                    // over `ItemLocationState::NotExists`.
                                    //
                                    // This is because:
                                    //
                                    // * For ensure, a predecessor would have
                                    //   created the item beforehand, so we
                                    //   don't want a successor's `NotExists`
                                    //   state to hide the node. e.g. a file
                                    //   download before uploading it somewhere
                                    //   else.
                                    //
                                    // * For clean, the successor's destination
                                    //   would be removed, but not its source.
                                    //   e.g. the upload would remove the
                                    //   destination file, and not the source,
                                    //   which would later be removed by the
                                    //   predecessor.
                                    //
                                    // Which means we need to prioritize the
                                    // styles from the most recent completed /
                                    // in-progress `referrer_item_id`.
                                    let (ControlFlow::Continue(item_location_state)
                                    | ControlFlow::Break(item_location_state)) = referrer_item_ids
                                        .iter()
                                        .filter_map(|referrer_item_id| {
                                            item_location_states.get(*referrer_item_id).copied()
                                        })
                                        .try_fold(
                                            ItemLocationState::NotExists,
                                            |_item_location_state_acc, item_location_state| {
                                                match item_location_state {
                                                    ItemLocationState::Exists => {
                                                        ControlFlow::Break(
                                                            ItemLocationState::Exists,
                                                        )
                                                    }
                                                    ItemLocationState::NotExists => {
                                                        ControlFlow::Continue(
                                                            ItemLocationState::NotExists,
                                                        )
                                                    }
                                                }
                                            },
                                        );

                                    let (ControlFlow::Continue(progress_status)
                                    | ControlFlow::Break(progress_status)) = referrer_item_ids
                                        .iter()
                                        .filter_map(|referrer_item_id| {
                                            item_progress_statuses.get(*referrer_item_id).cloned()
                                        })
                                        .try_fold(
                                            ProgressStatus::Initialized,
                                            |_progress_status_acc, progress_status| {
                                                match progress_status {
                                                    ProgressStatus::Initialized => {
                                                        ControlFlow::Continue(progress_status)
                                                    }
                                                    ProgressStatus::Interrupted => {
                                                        ControlFlow::Continue(progress_status)
                                                    }
                                                    ProgressStatus::ExecPending => {
                                                        ControlFlow::Continue(progress_status)
                                                    }
                                                    ProgressStatus::Queued => {
                                                        ControlFlow::Continue(progress_status)
                                                    }
                                                    ProgressStatus::Running
                                                    | ProgressStatus::RunningStalled
                                                    | ProgressStatus::UserPending => {
                                                        ControlFlow::Break(progress_status)
                                                    }
                                                    ProgressStatus::Complete(
                                                        ProgressComplete::Success,
                                                    ) => ControlFlow::Continue(progress_status),
                                                    ProgressStatus::Complete(
                                                        ProgressComplete::Fail,
                                                    ) => ControlFlow::Break(progress_status),
                                                }
                                            },
                                        );

                                    node_css_class_partials(
                                        cmd_block_item_interaction_type,
                                        item_location_state,
                                        progress_status,
                                    )
                                })
                        } else {
                            None
                        }
                    }
                }
            };

            if let Some(css_class_partials) = css_class_partials {
                let id = thing_id.clone().into_inner();
                let id_or_defaults = IdOrDefaults::Id(id);
                theme_styles.insert(id_or_defaults, css_class_partials);
            }
        });
}

#[cfg(feature = "output_progress")]
fn node_css_class_partials(
    cmd_block_item_interaction_type: CmdBlockItemInteractionType,
    item_location_state: ItemLocationState,
    progress_status: ProgressStatus,
) -> Option<CssClassPartials<'static>> {
    // 3. If any of them are running or complete, then it should be visible.
    let item_location_state_in_progress = ItemLocationStateInProgress::from(
        cmd_block_item_interaction_type,
        item_location_state,
        progress_status,
    );

    match item_location_state_in_progress {
        ItemLocationStateInProgress::NotExists => {
            let mut css_class_partials = CssClassPartials::with_capacity(1);
            css_class_partials.insert(ThemeAttr::Opacity, "15".to_string());
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::NotExistsError => {
            let mut css_class_partials = CssClassPartials::with_capacity(2);
            css_class_partials.insert(ThemeAttr::ShapeColor, "red".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::DiscoverInProgress => {
            let mut css_class_partials = CssClassPartials::with_capacity(3);
            css_class_partials.insert(ThemeAttr::ShapeColor, "yellow".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());
            css_class_partials.insert(
                ThemeAttr::Animate,
                "[node-stroke-dashoffset-move_1s_linear_infinite]".to_string(),
            );
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::DiscoverError => {
            let mut css_class_partials = CssClassPartials::with_capacity(3);
            css_class_partials.insert(ThemeAttr::ShapeColor, "amber".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());
            css_class_partials.insert(
                ThemeAttr::Animate,
                "[node-stroke-dashoffset-move_1s_linear_infinite]".to_string(),
            );
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::CreateInProgress => {
            let mut css_class_partials = CssClassPartials::with_capacity(3);
            css_class_partials.insert(ThemeAttr::ShapeColor, "blue".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());
            css_class_partials.insert(
                ThemeAttr::Animate,
                "[node-stroke-dashoffset-move_1s_linear_infinite]".to_string(),
            );
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::ModificationInProgress => {
            let mut css_class_partials = CssClassPartials::with_capacity(3);
            css_class_partials.insert(ThemeAttr::ShapeColor, "blue".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());
            css_class_partials.insert(
                ThemeAttr::Animate,
                "[node-stroke-dashoffset-move_1s_linear_infinite]".to_string(),
            );
            Some(css_class_partials)
        }
        ItemLocationStateInProgress::ExistsOk => None,
        ItemLocationStateInProgress::ExistsError => {
            let mut css_class_partials = CssClassPartials::with_capacity(1);
            css_class_partials.insert(ThemeAttr::ShapeColor, "red".to_string());
            Some(css_class_partials)
        }
    }
}

/// Calculates edges and styles from `ItemInteraction`s.
fn process_item_interactions(
    item_interactions_process_ctx: ItemInteractionsProcessCtx<'_, '_>,
) -> ItemInteractionsProcessed {
    let ItemInteractionsProcessCtx {
        outcome_diagram_variant,
        item_to_item_interactions,
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
    } = item_interactions_process_ctx;

    let mut diagram_edges = DiagramEdges::default();
    let item_id_to_edge_group_ids = item_to_item_interactions
        .iter()
        .map(|(item_id, item_interactions)| {
            let edge_visibility = EdgeVisibility::from_variant(outcome_diagram_variant, item_id);

            let edge_group_ids = item_interactions
                .iter()
                .flat_map(|item_interaction| {
                    let item_interaction_ctx = ItemInteractionCtx {
                        thing_id_to_item_locations,
                        item_location_to_thing_id_segments,
                        diagram_edges: &mut diagram_edges,
                        edge_visibility,
                    };

                    match item_interaction {
                        ItemInteraction::Push(item_interaction_push) => {
                            process_item_interaction_push(
                                item_interaction_ctx,
                                item_interaction_push,
                            )
                        }
                        ItemInteraction::Pull(item_interaction_pull) => {
                            process_item_interaction_pull(
                                item_interaction_ctx,
                                item_interaction_pull,
                            )
                        }
                        ItemInteraction::Within(item_interaction_within) => {
                            process_item_interaction_within(
                                item_interaction_ctx,
                                item_interaction_within,
                            )
                        }
                    }
                })
                .collect::<Vec<EdgeGroupId<'static>>>();

            (item_id.clone(), edge_group_ids)
        })
        .collect::<IndexMap<ItemId, Vec<EdgeGroupId<'static>>>>();

    ItemInteractionsProcessed {
        diagram_edges,
        item_id_to_edge_group_ids,
    }
}

/// Inserts an edge between the `from` and `to` nodes of an
/// [`ItemInteractionPush`].
fn process_item_interaction_push<'item_location>(
    item_interaction_ctx: ItemInteractionCtx<'_, 'item_location>,
    item_interaction_push: &'item_location ItemInteractionPush,
) -> Vec<EdgeGroupId<'static>> {
    let ItemInteractionCtx {
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
        diagram_edges,
        edge_visibility,
    } = item_interaction_ctx;
    // Use the innermost node from the interaction.
    // The `ThingId` for the item location is the longest thing ID that contains
    // all of the `thing_id_segment`s of the selected item location's ancestors.
    let thing_id_from = {
        let thing_id_from = thing_id_from_item_location(item_location_to_thing_id_segments, || {
            item_interaction_push.location_from().iter()
        });

        thing_id_with_ancestor_find(thing_id_to_item_locations, thing_id_from)
    };

    // Use the innermost node.
    let thing_id_to = {
        let thing_id_to = thing_id_from_item_location(item_location_to_thing_id_segments, || {
            item_interaction_push.location_to().iter()
        });

        thing_id_with_ancestor_find(thing_id_to_item_locations, thing_id_to)
    };

    let edge_group_id = format!("{thing_id_from}___{thing_id_to}");
    let edge_group_id = edge_group_id_new(edge_group_id);

    let mut css_class_partials = edge_css_class_partials(edge_visibility);
    css_class_partials.insert(ThemeAttr::StrokeWidth, "2".to_string());

    diagram_edges.layout_edge_insert(&edge_group_id, &thing_id_from, &thing_id_to);
    let things = vec![thing_id_from, thing_id_to];
    let edge_group = EdgeGroup::new(EdgeKind::Sequence, things);
    diagram_edges.edge_group_insert(edge_group_id.clone(), edge_group, css_class_partials);

    vec![edge_group_id]
}

/// Inserts the request and response edges between the `client` and `server`
/// nodes of an [`ItemInteractionPull`].
fn process_item_interaction_pull<'item_location>(
    item_interaction_ctx: ItemInteractionCtx<'_, 'item_location>,
    item_interaction_pull: &'item_location ItemInteractionPull,
) -> Vec<EdgeGroupId<'static>> {
    let ItemInteractionCtx {
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
        diagram_edges,
        edge_visibility,
    } = item_interaction_ctx;

    // Use the outermost `ItemLocationType::Host` node.
    let thing_id_client = thing_id_host_outermost(
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
        || item_interaction_pull.location_client().iter(),
    );

    // Use the innermost node, as that's where the file is written to.
    let thing_id_client_file = {
        let thing_id_client_file =
            thing_id_from_item_location(item_location_to_thing_id_segments, || {
                item_interaction_pull.location_client().iter()
            });

        thing_id_with_ancestor_find(thing_id_to_item_locations, thing_id_client_file)
    };

    // Use the innermost node.
    let thing_id_server = {
        let thing_id_server =
            thing_id_from_item_location(item_location_to_thing_id_segments, || {
                item_interaction_pull.location_server().iter()
            });

        thing_id_with_ancestor_find(thing_id_to_item_locations, thing_id_server)
    };

    let edge_group_id_request = format!("{thing_id_client}___{thing_id_server}___request");
    let edge_group_id_request = edge_group_id_new(edge_group_id_request);
    let edge_group_id_response = format!("{thing_id_client_file}___{thing_id_server}___response");
    let edge_group_id_response = edge_group_id_new(edge_group_id_response);

    let mut css_class_partials_request = edge_css_class_partials(edge_visibility);
    css_class_partials_request.insert(ThemeAttr::StrokeWidth, "1".to_string());
    let mut css_class_partials_response = edge_css_class_partials(edge_visibility);
    css_class_partials_response.insert(ThemeAttr::StrokeWidth, "2".to_string());

    // Nodes are laid out in the direction that data flows.
    diagram_edges.layout_edge_insert(
        &edge_group_id_response,
        &thing_id_server,
        &thing_id_client_file,
    );

    let things_request = vec![thing_id_client, thing_id_server.clone()];
    let edge_group_request = EdgeGroup::new(EdgeKind::Sequence, things_request);
    diagram_edges.edge_group_insert(
        edge_group_id_request.clone(),
        edge_group_request,
        css_class_partials_request,
    );

    let things_response = vec![thing_id_server, thing_id_client_file];
    let edge_group_response = EdgeGroup::new(EdgeKind::Sequence, things_response);
    diagram_edges.edge_group_insert(
        edge_group_id_response.clone(),
        edge_group_response,
        css_class_partials_response,
    );

    vec![edge_group_id_request, edge_group_id_response]
}

/// Indicates the node that is being waited upon by [`ItemInteractionWithin`].
///
/// The example diagram shows a self-loop edge when the item's step is focused,
/// and the current diagram animates the node while the item is executing.
fn process_item_interaction_within<'item_location>(
    item_interaction_ctx: ItemInteractionCtx<'_, 'item_location>,
    item_interaction_within: &'item_location ItemInteractionWithin,
) -> Vec<EdgeGroupId<'static>> {
    let ItemInteractionCtx {
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
        diagram_edges,
        edge_visibility,
    } = item_interaction_ctx;

    // Use the outermost `ItemLocationType::Host` node.
    let thing_id = thing_id_host_outermost(
        thing_id_to_item_locations,
        item_location_to_thing_id_segments,
        || item_interaction_within.location().iter(),
    );

    match edge_visibility {
        EdgeVisibility::OnProcessStepFocus => {
            let edge_group_id = format!("{thing_id}___within");
            let edge_group_id = edge_group_id_new(edge_group_id);
            let css_class_partials = edge_css_class_partials(edge_visibility);

            // A cyclic edge group with one thing is a self-loop.
            let things = vec![thing_id];
            let edge_group = EdgeGroup::new(EdgeKind::Cyclic, things);
            diagram_edges.edge_group_insert(edge_group_id.clone(), edge_group, css_class_partials);

            vec![edge_group_id]
        }
        EdgeVisibility::Visible => {
            let mut css_class_partials = CssClassPartials::with_capacity(3);
            css_class_partials.insert(
                ThemeAttr::Animate,
                "[node-stroke-dashoffset-move_1s_linear_infinite]".to_string(),
            );
            css_class_partials.insert(ThemeAttr::ShapeColor, "blue".to_string());
            css_class_partials.insert(ThemeAttr::StrokeStyle, "dashed".to_string());

            let id = thing_id.into_inner();
            let id_or_defaults = IdOrDefaults::Id(id);
            diagram_edges
                .theme_styles
                .insert(id_or_defaults, css_class_partials);

            Vec::new()
        }
        EdgeVisibility::Invisible => Vec::new(),
    }
}

/// Returns the `ThingId` of the outermost `ItemLocationType::Host` in the given
/// `ItemLocation` and its ancestors.
fn thing_id_host_outermost<'item_location, F, I>(
    thing_id_to_item_locations: &IndexMap<ThingId<'static>, &'item_location ItemLocation>,
    item_location_to_thing_id_segments: &mut HashMap<&'item_location ItemLocation, String>,
    item_location_iter_fn: F,
) -> ThingId<'static>
where
    F: Fn() -> I,
    I: Iterator<Item = &'item_location ItemLocation>,
{
    let item_location_ancestors_iter = || {
        let mut host_found = false;
        let mut location_iter = item_location_iter_fn();
        std::iter::from_fn(move || {
            if host_found {
                return None;
            }

            let item_location = location_iter.next();
            if let Some(item_location) = item_location.as_ref() {
                host_found = item_location.r#type() == ItemLocationType::Host;
            }
            item_location
        })
        .fuse()
    };

    let thing_id = thing_id_from_item_location(
        item_location_to_thing_id_segments,
        item_location_ancestors_iter,
    );

    thing_id_with_ancestor_find(thing_id_to_item_locations, thing_id)
}

fn edge_group_id_new(edge_group_id: String) -> EdgeGroupId<'static> {
    let id = id_new(edge_group_id);
    EdgeGroupId::from(id)
}

/// Returns the styles for an edge.
///
/// Edges are animated by `disposition`, so only the colour and visibility are
/// specified.
fn edge_css_class_partials(edge_visibility: EdgeVisibility) -> CssClassPartials<'static> {
    let mut css_class_partials = CssClassPartials::with_capacity(3);
    css_class_partials.insert(ThemeAttr::ShapeColor, "blue".to_string());

    let visibility = match edge_visibility {
        // Shown by focusing a process step.
        EdgeVisibility::OnProcessStepFocus => None,
        EdgeVisibility::Visible => Some("visible"),
        EdgeVisibility::Invisible => Some("invisible"),
    };
    if let Some(visibility) = visibility {
        let visibility = visibility.to_string();
        css_class_partials.insert(ThemeAttr::Visibility, visibility);
    }

    css_class_partials
}

/// Returns the node ID that ends with the calculated node ID, in case another
/// `Item` has provided an ancestor as context.
///
/// Not sure if we need to find the longest node ID (which incurs one more
/// sort), but the current implementation just returns the first match.
fn thing_id_with_ancestor_find(
    thing_id_to_item_locations: &IndexMap<ThingId<'static>, &ItemLocation>,
    thing_id_from: ThingId<'static>,
) -> ThingId<'static> {
    thing_id_to_item_locations
        .keys()
        .find(|thing_id| thing_id.ends_with(thing_id_from.as_str()))
        .cloned()
        .unwrap_or(thing_id_from)
}

/// Returns a map of `ThingId` to the `ItemLocation` it is associated with, and
/// the `ThingHierarchy` constructed from the `ItemLocationTree`s.
fn thing_id_mappings_and_hierarchy<'item_location>(
    item_location_trees: &'item_location [ItemLocationTree],
    item_location_count: usize,
    #[cfg(feature = "output_progress")] item_location_to_item_id_sets: &'item_location HashMap<
        ItemLocation,
        HashSet<ItemId>,
    >,
) -> ThingIdMappingsAndHierarchy<'item_location> {
    let thing_id_mappings_and_hierarchy = ThingIdMappingsAndHierarchy {
        thing_id_to_item_locations: IndexMap::with_capacity(item_location_count),
        item_location_to_thing_id_segments: HashMap::with_capacity(item_location_count),
        thing_hierarchy: ThingHierarchy::with_capacity(item_location_trees.len()),
        #[cfg(feature = "output_progress")]
        thing_id_to_item_id_sets: HashMap::with_capacity(item_location_count),
    };

    item_location_trees.iter().fold(
        thing_id_mappings_and_hierarchy,
        |mut thing_id_mappings_and_hierarchy, item_location_tree| {
            let ThingIdMappingsAndHierarchy {
                thing_id_to_item_locations,
                item_location_to_thing_id_segments,
                thing_hierarchy,
                #[cfg(feature = "output_progress")]
                thing_id_to_item_id_sets,
            } = &mut thing_id_mappings_and_hierarchy;

            let item_location = item_location_tree.item_location();

            // Probably won't go more than 8 deep.
            let mut item_location_ancestors = SmallVec::<&ItemLocation, 8>::new();
            item_location_ancestors.push(item_location);

            let thing_id = thing_id_from_item_location(item_location_to_thing_id_segments, || {
                item_location_ancestors.clone().into_iter()
            });

            thing_id_to_item_locations.insert(thing_id.clone(), item_location);

            // Track the items that this node is associated with.
            #[cfg(feature = "output_progress")]
            {
                let referrer_item_ids = item_location_to_item_id_sets.get(item_location);
                if let Some(referrer_item_ids) = referrer_item_ids {
                    if let Some(node_referrer_item_ids) =
                        thing_id_to_item_id_sets.get_mut(&thing_id)
                    {
                        node_referrer_item_ids.extend(referrer_item_ids);
                    } else {
                        let mut node_referrer_item_ids =
                            HashSet::with_capacity(referrer_item_ids.len());
                        node_referrer_item_ids.extend(referrer_item_ids.iter());
                        thing_id_to_item_id_sets.insert(thing_id.clone(), node_referrer_item_ids);
                    }
                }
            }

            let thing_hierarchy_top_level = thing_hierarchy_build_and_item_location_insert(
                item_location_tree,
                thing_id_to_item_locations,
                item_location_to_thing_id_segments,
                item_location_ancestors,
                #[cfg(feature = "output_progress")]
                item_location_to_item_id_sets,
                #[cfg(feature = "output_progress")]
                thing_id_to_item_id_sets,
            );
            thing_hierarchy.insert(thing_id, thing_hierarchy_top_level);

            thing_id_mappings_and_hierarchy
        },
    )
}

/// Returns the [`ThingId`] for the given [`ItemLocation`].
///
/// This is computed from all of the node ID segments from all of the node's
/// ancestors.
fn thing_id_from_item_location<'item_location, F, I>(
    item_location_to_thing_id_segments: &mut HashMap<&'item_location ItemLocation, String>,
    item_location_ancestors_iter_fn: F,
) -> ThingId<'static>
where
    F: Fn() -> I,
    I: Iterator<Item = &'item_location ItemLocation>,
{
    let item_location_ancestors_iter_for_capacity = item_location_ancestors_iter_fn();
    let capacity = item_location_ancestors_iter_for_capacity.fold(
        0usize,
        |capacity_acc, item_location_ancestor| {
            let thing_id_segment = item_location_to_thing_id_segments
                .entry(item_location_ancestor)
                .or_insert_with(move || {
                    thing_id_segment_from_item_location(item_location_ancestor)
                });

            capacity_acc + thing_id_segment.len() + 3
        },
    );
    let mut thing_id = item_location_ancestors_iter_fn()
        .filter_map(|item_location_ancestor| {
            item_location_to_thing_id_segments.get(item_location_ancestor)
        })
        .fold(
            String::with_capacity(capacity),
            |mut thing_id_buffer, thing_id_segment| {
                thing_id_buffer.push_str(thing_id_segment);
                thing_id_buffer.push_str("___");
                thing_id_buffer
            },
        );

    thing_id.truncate(thing_id.len() - "___".len());

    let id = id_new(thing_id);
    ThingId::from(id)
}

/// Returns a `&str` segment that can be used as part of the `ThingId` for the
/// given [`ItemLocation`].
///
/// An [`ItemLocation`]'s [`ThingId`] needs to be joined with the parent
/// segments from its ancestors, otherwise two different `path__path_to_file`
/// [`ItemLocation`]s may be accidentally merged.
fn thing_id_segment_from_item_location(item_location: &ItemLocation) -> String {
    let item_location_type = match item_location.r#type() {
        ItemLocationType::Group => "group",
        ItemLocationType::Host => "host",
        ItemLocationType::Path => "path",
    };
    let name = item_location.name();
    let name_transformed =
        name.chars()
            .fold(String::with_capacity(name.len()), |mut name_acc, c| {
                match c {
                    'a'..='z' | '0'..='9' => name_acc.push(c),
                    'A'..='Z' => c.to_lowercase().for_each(|c| name_acc.push(c)),
                    _ => name_acc.push_str("__"),
                }
                name_acc
            });

    format!("{item_location_type}___{name_transformed}")
}

/// Recursively constructs the `ThingHierarchy` and populates a map to
/// facilitate calculation of `InputDiagram` representing `ItemLocation`s.
///
/// Each `Node` corresponds to one `ItemLocation`.
///
/// Because:
///
/// * Each `ItemInteraction` can include multiple `ItemLocation`s -- both nested
///   and separate, and
/// * We need to style each node
///
/// it is useful to be able to retrieve the `ItemLocation` for each `Node` we
/// are adding attributes for.
fn thing_hierarchy_build_and_item_location_insert<'item_location>(
    item_location_tree: &'item_location ItemLocationTree,
    thing_id_to_item_locations: &mut IndexMap<ThingId<'static>, &'item_location ItemLocation>,
    item_location_to_thing_id_segments: &mut HashMap<&'item_location ItemLocation, String>,
    item_location_ancestors: SmallVec<&'item_location ItemLocation, 8>,
    #[cfg(feature = "output_progress")] item_location_to_item_id_sets: &'item_location HashMap<
        ItemLocation,
        HashSet<ItemId>,
    >,
    #[cfg(feature = "output_progress")] thing_id_to_item_id_sets: &mut HashMap<
        ThingId<'static>,
        HashSet<&'item_location ItemId>,
    >,
) -> ThingHierarchy<'static> {
    let mut thing_hierarchy = ThingHierarchy::with_capacity(item_location_tree.children().len());

    item_location_tree
        .children()
        .iter()
        .for_each(|child_item_location_tree| {
            let child_item_location = child_item_location_tree.item_location();
            let mut child_item_location_ancestors = item_location_ancestors.clone();
            child_item_location_ancestors.push(child_item_location);

            let child_thing_id =
                thing_id_from_item_location(item_location_to_thing_id_segments, || {
                    child_item_location_ancestors.clone().into_iter()
                });
            thing_id_to_item_locations.insert(child_thing_id.clone(), child_item_location);

            // Track the items that this node is associated with.
            #[cfg(feature = "output_progress")]
            {
                let referrer_item_ids = item_location_to_item_id_sets.get(child_item_location);
                if let Some(referrer_item_ids) = referrer_item_ids {
                    if let Some(node_referrer_item_ids) =
                        thing_id_to_item_id_sets.get_mut(&child_thing_id)
                    {
                        node_referrer_item_ids.extend(referrer_item_ids);
                    } else {
                        let mut node_referrer_item_ids =
                            HashSet::with_capacity(referrer_item_ids.len());
                        node_referrer_item_ids.extend(referrer_item_ids.iter());
                        thing_id_to_item_id_sets
                            .insert(child_thing_id.clone(), node_referrer_item_ids);
                    }
                }
            }

            let child_hierarchy = thing_hierarchy_build_and_item_location_insert(
                child_item_location_tree,
                thing_id_to_item_locations,
                item_location_to_thing_id_segments,
                child_item_location_ancestors,
                #[cfg(feature = "output_progress")]
                item_location_to_item_id_sets,
                #[cfg(feature = "output_progress")]
                thing_id_to_item_id_sets,
            );
            thing_hierarchy.insert(child_thing_id, child_hierarchy);
        });

    thing_hierarchy
}

struct ThingIdMappingsAndHierarchy<'item_location> {
    thing_id_to_item_locations: IndexMap<ThingId<'static>, &'item_location ItemLocation>,
    item_location_to_thing_id_segments: HashMap<&'item_location ItemLocation, String>,
    thing_hierarchy: ThingHierarchy<'static>,
    /// Mapping to Item IDs that interact with the `ItemLocation` that the
    /// `ThingId` represents.
    #[cfg(feature = "output_progress")]
    thing_id_to_item_id_sets: HashMap<ThingId<'static>, HashSet<&'item_location ItemId>>,
}

/// Edges between things, and the styles of edges and things.
#[derive(Default)]
struct DiagramEdges {
    thing_interactions: ThingInteractions<'static>,
    thing_layout_edges: ThingLayoutEdges<'static>,
    theme_styles: ThemeStyles<'static>,
}

impl DiagramEdges {
    fn edge_group_insert(
        &mut self,
        edge_group_id: EdgeGroupId<'static>,
        edge_group: EdgeGroup<'static>,
        css_class_partials: CssClassPartials<'static>,
    ) {
        let id = edge_group_id.clone().into_inner();
        let id_or_defaults = IdOrDefaults::Id(id);
        self.theme_styles.insert(id_or_defaults, css_class_partials);
        self.thing_interactions.insert(edge_group_id, edge_group);
    }

    /// Positions `thing_id_to` after `thing_id_from`.
    ///
    /// Interaction edges don't affect where `disposition` places things, so
    /// this is needed to lay things out by how they interact.
    fn layout_edge_insert(
        &mut self,
        edge_group_id: &EdgeGroupId<'static>,
        thing_id_from: &ThingId<'static>,
        thing_id_to: &ThingId<'static>,
    ) {
        if thing_id_from == thing_id_to {
            return;
        }

        let edge_id = format!("{}___layout", edge_group_id.clone().into_inner());
        let edge_id = id_new(edge_id);
        let edge_id = EdgeId::from(edge_id);
        let from = thing_id_from.clone().into_inner();
        let to = thing_id_to.clone().into_inner();
        let layout_edge = LayoutEdge::new(from, to);
        self.thing_layout_edges.insert(edge_id, layout_edge);
    }
}

/// When an edge is shown.
#[derive(Clone, Copy)]
enum EdgeVisibility {
    /// The edge is shown when the item's process step is focused.
    OnProcessStepFocus,
    /// The edge is always shown.
    Visible,
    /// The edge is hidden.
    Invisible,
}

impl EdgeVisibility {
    /// Returns the visibility of the edges of the given item.
    fn from_variant(outcome_diagram_variant: &OutcomeDiagramVariant, item_id: &ItemId) -> Self {
        match outcome_diagram_variant {
            OutcomeDiagramVariant::Example => Self::OnProcessStepFocus,
            #[cfg(feature = "output_progress")]
            OutcomeDiagramVariant::Current {
                item_progress_statuses,
                ..
            } => {
                let item_executing = matches!(
                    item_progress_statuses.get(item_id),
                    Some(
                        ProgressStatus::Running
                            | ProgressStatus::RunningStalled
                            | ProgressStatus::UserPending
                    )
                );
                if item_executing {
                    Self::Visible
                } else {
                    Self::Invisible
                }
            }
            #[cfg(not(feature = "output_progress"))]
            OutcomeDiagramVariant::Current {} => {
                let _item_id = item_id;
                Self::Invisible
            }
        }
    }
}

struct ItemInteractionsProcessCtx<'f, 'item_location> {
    outcome_diagram_variant: &'f OutcomeDiagramVariant,
    item_to_item_interactions: &'item_location IndexMap<ItemId, Vec<ItemInteraction>>,
    thing_id_to_item_locations: &'f IndexMap<ThingId<'static>, &'item_location ItemLocation>,
    item_location_to_thing_id_segments: &'f mut HashMap<&'item_location ItemLocation, String>,
}

struct ItemInteractionCtx<'f, 'item_location> {
    thing_id_to_item_locations: &'f IndexMap<ThingId<'static>, &'item_location ItemLocation>,
    item_location_to_thing_id_segments: &'f mut HashMap<&'item_location ItemLocation, String>,
    diagram_edges: &'f mut DiagramEdges,
    edge_visibility: EdgeVisibility,
}

struct ItemInteractionsProcessed {
    diagram_edges: DiagramEdges,
    item_id_to_edge_group_ids: IndexMap<ItemId, Vec<EdgeGroupId<'static>>>,
}
