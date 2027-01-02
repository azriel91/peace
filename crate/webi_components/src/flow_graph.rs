#[cfg(feature = "server")]
use dioxus::prelude::dioxus_server;
use dioxus::{
    fullstack::get,
    html::{div::div, p::p, GlobalAttributesExtension},
    prelude::{
        component, dioxus_fullstack, dioxus_signals, dioxus_vdom, html, rsx, spawn, use_effect,
        use_signal, Element, ReadableExt, ServerFnError, WritableExt,
    },
};
use gloo_timers::future::TimeoutFuture;
use peace_webi_model::FlowSvgs;

/// Renders the example progress and outcome diagrams of the flow.
///
/// # Future
///
/// * Take in whether any execution is running. Use that info to style
///   nodes/edges.
/// * Take in values so they can be rendered, or `Signal`s, to notify the
///   component that will render values about which node is selected.
#[component]
pub fn FlowGraph() -> Element {
    let mut flow_svgs = use_signal(FlowSvgs::default);

    // Effects only run in the browser, so the server does not call the server
    // function while rendering the page.
    use_effect(move || {
        spawn(async move {
            loop {
                if let Ok(flow_svgs_new) = flow_svgs_example_fetch().await {
                    // The server renders the diagrams after it starts.
                    let rendered = !flow_svgs_new.progress_svg.is_empty()
                        && !flow_svgs_new.outcome_svg.is_empty();
                    if rendered {
                        flow_svgs.set(flow_svgs_new);
                        break;
                    }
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
            if progress_svg.is_empty() {
                p { "Loading graph..." }
            } else {
                div { dangerous_inner_html: "{progress_svg}" }
                div { dangerous_inner_html: "{outcome_svg}" }
            }
        }
    }
}

/// Returns the SVGs of the example progress and outcome diagrams of the flow.
#[get(
    "/api/webi/flow_svgs_example",
    flow_id: dioxus::server::axum::Extension<peace_flow_model::FlowId>,
    flow_progress_diagrams: dioxus::server::axum::Extension<
        peace_webi_model::FlowProgressDiagrams<peace_flow_model::FlowId>,
    >,
    flow_outcome_diagrams: dioxus::server::axum::Extension<
        peace_webi_model::FlowOutcomeDiagrams<peace_flow_model::FlowId>,
    >
)]
async fn flow_svgs_example_fetch() -> Result<FlowSvgs, ServerFnError> {
    let flow_id = &flow_id.0;
    let progress_svg = flow_progress_diagrams
        .lock()
        .ok()
        .and_then(|flow_diagrams| {
            flow_diagrams
                .get(flow_id)
                .map(|flow_diagram| flow_diagram.svg.clone())
        });
    let outcome_svg = flow_outcome_diagrams.lock().ok().and_then(|flow_diagrams| {
        flow_diagrams
            .get(flow_id)
            .map(|flow_diagram| flow_diagram.svg.clone())
    });

    let progress_svg = progress_svg.unwrap_or_default();
    let outcome_svg = outcome_svg.unwrap_or_default();
    let revisions = Default::default();
    let flow_svgs = FlowSvgs {
        progress_svg,
        outcome_svg,
        revisions,
    };

    Ok(flow_svgs)
}
