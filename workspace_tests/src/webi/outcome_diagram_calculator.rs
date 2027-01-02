use disposition_input_ir_model::EdgeAnimationActive;
use disposition_input_ir_rt::DiagramGenerator;
use peace::{
    flow_model::flow_id,
    flow_rt::{Flow, ItemGraphBuilder},
    item_model::item_id,
    params::{MappingFnReg, ParamsSpec, ParamsSpecs},
    resource_rt::{
        resources::ts::{Empty, SetUp},
        Resources,
    },
    rt_model::ItemRt,
    webi::output::OutcomeDiagramCalculator,
    webi_model::OutcomeDiagramVariant,
};
use peace_items::file_download::{FileDownloadError, FileDownloadItem, FileDownloadParams};

#[derive(Debug)]
struct WebApp;

#[derive(Debug, thiserror::Error)]
enum OutcomeDiagramError {
    #[error(transparent)]
    FileDownload(#[from] FileDownloadError),
    #[error(transparent)]
    Peace(#[from] peace::rt_model::Error),
}

#[tokio::test]
async fn calculate_example_renders_to_svg() -> Result<(), Box<dyn std::error::Error>> {
    let item_id = item_id!("web_app_download");
    let item_graph = {
        let mut item_graph_builder = ItemGraphBuilder::<OutcomeDiagramError>::new();
        let file_download_item = FileDownloadItem::<WebApp>::new(item_id.clone());
        item_graph_builder.add_fn(file_download_item.into());
        item_graph_builder.build()
    };
    let flow = Flow::new(flow_id!("web_app"), item_graph);
    let mut resources = Resources::<Empty>::new();
    for item in flow.graph().iter() {
        item.setup(&mut resources).await?;
    }
    let resources = Resources::<SetUp>::from(resources);
    let mut params_specs = ParamsSpecs::new();
    let src = url::Url::parse("https://example.com/web_app.tar")?;
    let dest = std::path::PathBuf::from("web_app.tar");
    let file_download_params = FileDownloadParams::<WebApp>::new(src, dest);
    let params_spec = ParamsSpec::from(file_download_params);
    params_specs.insert(item_id, params_spec);
    let mapping_fn_reg = MappingFnReg::new();

    let input_diagram = OutcomeDiagramCalculator::calculate(
        &flow,
        &params_specs,
        &mapping_fn_reg,
        &resources,
        OutcomeDiagramVariant::Example,
    );

    assert!(!input_diagram.things.is_empty());
    assert!(!input_diagram.thing_interactions.is_empty());
    assert!(!input_diagram.processes.is_empty());

    let edge_animation_active = EdgeAnimationActive::OnProcessStepFocus;
    let diagram_generated = DiagramGenerator::generate(&input_diagram, edge_animation_active)?;

    assert!(diagram_generated.svg.contains("<svg"));
    Ok(())
}
