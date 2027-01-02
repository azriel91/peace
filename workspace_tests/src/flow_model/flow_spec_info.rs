use peace::{
    data::fn_graph::{Edge, WouldCycle},
    flow_model::{
        disposition_input_model::{
            edge::{EdgeGroup, EdgeKind},
            theme::{CssClassPartials, IdOrDefaults, StyleAlias},
            thing::{ThingHierarchy, ThingId},
        },
        disposition_model_common::{edge::EdgeGroupId, Id},
        flow_id, FlowSpecInfo,
    },
    flow_rt::{Flow, ItemGraph, ItemGraphBuilder},
    item_model::item_id,
};
use peace_items::blank::BlankItem;

use crate::PeaceTestError;

#[test]
fn to_progress_input_diagram() -> Result<(), Box<dyn std::error::Error>> {
    let flow_spec_info = flow_spec_info()?;

    let input_diagram = flow_spec_info.to_progress_input_diagram();

    let thing_ids = ["a", "b", "c", "d", "e", "f"];
    let thing_hierarchy_expected = thing_ids
        .iter()
        .map(|thing_id| (thing_id_new(thing_id), ThingHierarchy::new()))
        .collect::<ThingHierarchy<'static>>();
    assert_eq!(thing_hierarchy_expected, input_diagram.things);

    thing_ids.iter().for_each(|thing_id| {
        let thing_name = input_diagram.thing_names.get(&thing_id_new(thing_id));
        assert_eq!(Some(*thing_id), thing_name.map(String::as_str));

        let id = thing_id_new(thing_id).into_inner();
        let css_class_partials = input_diagram
            .theme_default
            .base_styles
            .get(&IdOrDefaults::Id(id));
        let style_aliases_applied =
            css_class_partials.map(CssClassPartials::style_aliases_applied);
        assert_eq!(Some(&[StyleAlias::CircleMd][..]), style_aliases_applied);
    });

    let edges = input_diagram
        .thing_dependencies
        .iter()
        .map(|(edge_group_id, edge_group)| (edge_group_id.clone(), edge_group.clone()))
        .collect::<Vec<_>>();
    let edges_expected = [
        ("a", "c"),
        ("a", "b"),
        ("b", "e"),
        ("c", "d"),
        ("d", "e"),
        ("f", "e"),
    ];
    assert_eq!(edges_expected.len(), edges.len());
    edges_expected.iter().for_each(|(from, to)| {
        let edge_group_id = format!("{from}__{to}");
        let edge_group_id = Id::try_from(edge_group_id).expect("Expected valid `Id`.");
        let edge_group_id = EdgeGroupId::from(edge_group_id);
        let things = vec![thing_id_new(from), thing_id_new(to)];
        let edge_group = EdgeGroup::new(EdgeKind::Sequence, things);
        assert!(
            edges.contains(&(edge_group_id, edge_group)),
            "Expected an edge from `{from}` to `{to}`."
        );
    });
    Ok(())
}

fn thing_id_new(thing_id: &str) -> ThingId<'static> {
    let id = Id::try_from(thing_id.to_string()).expect("Expected valid `Id`.");
    ThingId::from(id)
}

#[test]
fn clone() -> Result<(), Box<dyn std::error::Error>> {
    let flow_spec_info = flow_spec_info()?;

    assert_eq!(flow_spec_info, Clone::clone(&flow_spec_info));
    Ok(())
}

#[test]
fn debug() -> Result<(), Box<dyn std::error::Error>> {
    let flow_spec_info = flow_spec_info()?;

    assert_eq!(
        "FlowSpecInfo { \
            flow_id: FlowId(\"flow_id\"), \
            graph_info: GraphInfo { \
                graph: Dag { graph: Graph { Ty: \"Directed\", node_count: 6, edge_count: 9, edges: (0, 1), (0, 2), (1, 4), (2, 3), (3, 4), (5, 4), (1, 2), (5, 1), (0, 5), node weights: {0: ItemSpecInfo { item_id: ItemId(\"a\") }, 1: ItemSpecInfo { item_id: ItemId(\"b\") }, 2: ItemSpecInfo { item_id: ItemId(\"c\") }, 3: ItemSpecInfo { item_id: ItemId(\"d\") }, 4: ItemSpecInfo { item_id: ItemId(\"e\") }, 5: ItemSpecInfo { item_id: ItemId(\"f\") }}, edge weights: {0: Contains, 1: Logic, 2: Logic, 3: Contains, 4: Logic, 5: Logic, 6: Data, 7: Data, 8: Data} }, cycle_state: DfsSpace { dfs: Dfs { stack: [], discovered: FixedBitSet { data: 0x10, capacity: 0, length: 0 } } } } \
            } \
        }",
        format!("{flow_spec_info:?}")
    );
    Ok(())
}

#[test]
fn serialize() -> Result<(), Box<dyn std::error::Error>> {
    let flow_spec_info = flow_spec_info()?;

    assert_eq!(
        r#"flow_id: flow_id
graph_info:
  graph:
    nodes:
    - item_id: a
    - item_id: b
    - item_id: c
    - item_id: d
    - item_id: e
    - item_id: f
    node_holes: []
    edge_property: directed
    edges:
    - - 0
      - 1
      - Contains
    - - 0
      - 2
      - Logic
    - - 1
      - 4
      - Logic
    - - 2
      - 3
      - Contains
    - - 3
      - 4
      - Logic
    - - 5
      - 4
      - Logic
    - - 1
      - 2
      - Data
    - - 5
      - 1
      - Data
    - - 0
      - 5
      - Data
"#,
        serde_yaml::to_string(&flow_spec_info)?
    );
    Ok(())
}

#[test]
fn deserialize() -> Result<(), Box<dyn std::error::Error>> {
    let flow_spec_info = flow_spec_info()?;

    assert_eq!(
        flow_spec_info,
        serde_yaml::from_str(
            r#"flow_id: flow_id
graph_info:
  graph:
    nodes:
    - item_id: a
    - item_id: b
    - item_id: c
    - item_id: d
    - item_id: e
    - item_id: f
    node_holes: []
    edge_property: directed
    edges:
    - [0, 1, Contains]
    - [0, 2, Logic]
    - [1, 4, Logic]
    - [2, 3, Contains]
    - [3, 4, Logic]
    - [5, 4, Logic]
    - [1, 2, Data]
    - [5, 1, Data]
    - [0, 5, Data]
"#
        )?
    );
    Ok(())
}

fn flow_spec_info() -> Result<FlowSpecInfo, WouldCycle<Edge>> {
    let flow_spec_info: FlowSpecInfo = {
        let flow = Flow::new(flow_id!("flow_id"), complex_graph()?);
        flow.flow_spec_info()
    };
    Ok(flow_spec_info)
}

fn complex_graph() -> Result<ItemGraph<PeaceTestError>, WouldCycle<Edge>> {
    // Progress:
    //
    // ```text
    // a - b --------- e
    //   \          / /
    //    '-- c - d  /
    //              /
    //   f --------'
    // ```
    //
    // Outcome:
    //
    // ```text
    // .-a---.     .-e-.
    // |.-b-.|     '---'
    // |'---'| .-c---.
    // '-----' |.-d-.|
    //         |'---'|
    // .-f-.   '-----'
    // '---'
    // ```
    let mut item_graph_builder = ItemGraphBuilder::new();
    let [fn_id_a, fn_id_b, fn_id_c, fn_id_d, fn_id_e, fn_id_f] = item_graph_builder.add_fns([
        BlankItem::<()>::new(item_id!("a")).into(),
        BlankItem::<()>::new(item_id!("b")).into(),
        BlankItem::<()>::new(item_id!("c")).into(),
        BlankItem::<()>::new(item_id!("d")).into(),
        BlankItem::<()>::new(item_id!("e")).into(),
        BlankItem::<()>::new(item_id!("f")).into(),
    ]);
    item_graph_builder.add_contains_edge(fn_id_a, fn_id_b)?;
    item_graph_builder.add_logic_edge(fn_id_a, fn_id_c)?;
    item_graph_builder.add_logic_edge(fn_id_b, fn_id_e)?;
    item_graph_builder.add_contains_edge(fn_id_c, fn_id_d)?;
    item_graph_builder.add_logic_edge(fn_id_d, fn_id_e)?;
    item_graph_builder.add_logic_edge(fn_id_f, fn_id_e)?;

    let item_graph = item_graph_builder.build();
    Ok(item_graph)
}
