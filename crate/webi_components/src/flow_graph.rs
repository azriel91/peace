use leptos::{
    component,
    prelude::{ClassAttribute, ElementChild, Get, InnerHtmlAttribute, ServerFnError, Transition},
    server, view, IntoView,
};

/// Renders the flow graph.
///
/// # Future
///
/// * Take in whether any execution is running. Use that info to style
///   nodes/edges.
/// * Take in values so they can be rendered, or `WriteSignal`s, to notify the
///   component that will render values about which node is selected.
#[component]
pub fn FlowGraph() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ProgressGraph />
            <OutcomeGraph />
        </div>
    }
}

#[server]
async fn progress_svg_fetch() -> Result<String, ServerFnError> {
    use leptos::prelude::{Get, ReadSignal};
    use peace_flow_model::FlowId;
    use peace_webi_model::FlowProgressDiagrams;

    let flow_id = leptos::prelude::use_context::<ReadSignal<FlowId>>();
    let flow_progress_diagrams = leptos::prelude::use_context::<FlowProgressDiagrams<FlowId>>();
    let svg = if let Some(flow_progress_diagrams) = flow_progress_diagrams {
        let flow_progress_diagrams = flow_progress_diagrams.lock().ok();

        flow_id
            .as_ref()
            .map(Get::get)
            .zip(flow_progress_diagrams)
            .and_then(|(flow_id, flow_progress_diagrams)| {
                flow_progress_diagrams
                    .get(&flow_id)
                    .map(|flow_diagram| flow_diagram.svg.clone())
            })
            .unwrap_or_default()
    } else {
        String::new()
    };

    Ok(svg)
}

#[component]
fn ProgressGraph() -> impl IntoView {
    let svg = leptos::prelude::LocalResource::new(|| async {
        progress_svg_fetch().await.unwrap_or_default()
    });

    view! {
        <Transition fallback=move || view! { <p>"Loading graph..."</p> }>
            <div inner_html=move || svg.get().unwrap_or_default()></div>
        </Transition>
    }
}

#[server]
async fn outcome_svg_fetch() -> Result<String, ServerFnError> {
    use leptos::prelude::{Get, ReadSignal};
    use peace_flow_model::FlowId;
    use peace_webi_model::FlowOutcomeDiagrams;

    let flow_id = leptos::prelude::use_context::<ReadSignal<FlowId>>();
    let flow_outcome_diagrams = leptos::prelude::use_context::<FlowOutcomeDiagrams<FlowId>>();
    let svg = if let Some(flow_outcome_diagrams) = flow_outcome_diagrams {
        let flow_outcome_diagrams = flow_outcome_diagrams.lock().ok();

        flow_id
            .as_ref()
            .map(Get::get)
            .zip(flow_outcome_diagrams)
            .and_then(|(flow_id, flow_outcome_diagrams)| {
                flow_outcome_diagrams
                    .get(&flow_id)
                    .map(|flow_diagram| flow_diagram.svg.clone())
            })
            .unwrap_or_default()
    } else {
        String::new()
    };

    Ok(svg)
}

#[component]
fn OutcomeGraph() -> impl IntoView {
    let svg = leptos::prelude::LocalResource::new(|| async {
        outcome_svg_fetch().await.unwrap_or_default()
    });

    view! {
        <Transition fallback=move || view! { <p>"Loading graph..."</p> }>
            <div inner_html=move || svg.get().unwrap_or_default()></div>
        </Transition>
    }
}
