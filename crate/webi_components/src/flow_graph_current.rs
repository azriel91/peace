#[cfg(feature = "server")]
use dioxus::prelude::dioxus_server;
use dioxus::{
    fullstack::post,
    html::{div::div, GlobalAttributesExtension},
    prelude::{
        component, dioxus_fullstack, dioxus_signals, dioxus_vdom, html, rsx, spawn, use_effect,
        use_signal, Element, ReadableExt, ServerFnError, WritableExt,
    },
};
use gloo_timers::future::TimeoutFuture;
use peace_webi_model::{FlowSvgRevisions, FlowSvgs};

/// Renders the progress and outcome diagrams of the latest command execution.
///
/// # Future
///
/// * Take in whether any execution is running. Use that info to style
///   nodes/edges.
/// * Take in values so they can be rendered, or `Signal`s, to notify the
///   component that will render values about which node is selected.
#[component]
pub fn FlowGraphCurrent() -> Element {
    let mut flow_svgs = use_signal(FlowSvgs::default);

    // Effects only run in the browser, so the server does not call the server
    // function while rendering the page.
    use_effect(move || {
        spawn(async move {
            loop {
                let revisions_known = flow_svgs.peek().revisions;
                if let Ok(Some(flow_svgs_new)) = flow_svgs_current_fetch(revisions_known).await {
                    flow_svgs.set(flow_svgs_new);
                }

                TimeoutFuture::new(250).await;
            }
        });
    });

    let flow_svgs = flow_svgs.read();
    let FlowSvgs {
        progress_svg,
        outcome_svg,
        revisions: _,
    } = &*flow_svgs;

    rsx! {
        div {
            class: "flex items-center justify-center",
            div { dangerous_inner_html: "{progress_svg}" }
            div { dangerous_inner_html: "{outcome_svg}" }
        }
    }
}

/// Returns the SVGs of the latest command execution, if their revisions are
/// different to `revisions_known`.
#[post(
    "/api/webi/flow_svgs_current",
    cmd_execution_id: dioxus::server::axum::Extension<
        std::sync::Arc<std::sync::Mutex<Option<peace_cmd_model::CmdExecutionId>>>,
    >,
    flow_progress_diagrams: dioxus::server::axum::Extension<
        peace_webi_model::FlowProgressDiagrams<peace_cmd_model::CmdExecutionId>,
    >,
    flow_outcome_diagrams: dioxus::server::axum::Extension<
        peace_webi_model::FlowOutcomeDiagrams<peace_cmd_model::CmdExecutionId>,
    >
)]
async fn flow_svgs_current_fetch(
    revisions_known: FlowSvgRevisions,
) -> Result<Option<FlowSvgs>, ServerFnError> {
    let cmd_execution_id = cmd_execution_id.lock().ok().as_deref().copied().flatten();
    let Some(cmd_execution_id) = cmd_execution_id else {
        return Ok(None);
    };

    let flow_progress_diagrams = flow_progress_diagrams.lock().ok();
    let flow_outcome_diagrams = flow_outcome_diagrams.lock().ok();
    let flow_diagram_progress = flow_progress_diagrams
        .as_ref()
        .and_then(|flow_diagrams| flow_diagrams.get(&cmd_execution_id));
    let flow_diagram_outcome = flow_outcome_diagrams
        .as_ref()
        .and_then(|flow_diagrams| flow_diagrams.get(&cmd_execution_id));

    let flow_svgs = flow_diagram_progress.zip(flow_diagram_outcome).and_then(
        |(flow_diagram_progress, flow_diagram_outcome)| {
            let revisions = FlowSvgRevisions {
                progress: flow_diagram_progress.revision,
                outcome: flow_diagram_outcome.revision,
            };
            if revisions == revisions_known {
                return None;
            }

            let progress_svg = flow_diagram_progress.svg.clone();
            let outcome_svg = flow_diagram_outcome.svg.clone();
            let flow_svgs = FlowSvgs {
                progress_svg,
                outcome_svg,
                revisions,
            };
            Some(flow_svgs)
        },
    );

    Ok(flow_svgs)
}
