use leptos::{
    component,
    prelude::{ClassAttribute, ElementChild, Get, InnerHtmlAttribute, ServerFnError, Set},
    server, view, IntoView,
};

/// Renders the flow graph of the latest command execution.
///
/// # Future
///
/// * Take in whether any execution is running. Use that info to style
///   nodes/edges.
/// * Take in values so they can be rendered, or `WriteSignal`s, to notify the
///   component that will render values about which node is selected.
#[component]
pub fn FlowGraphCurrent() -> impl IntoView {
    let (progress_svg, progress_svg_set) = leptos::prelude::signal(String::new());
    let (outcome_svg, outcome_svg_set) = leptos::prelude::signal(String::new());

    leptos::prelude::LocalResource::new(move || async move {
        use gloo_timers::future::TimeoutFuture;
        use leptos::prelude::GetUntracked;

        loop {
            if let Ok(Some((progress_svg_new, outcome_svg_new))) = svgs_fetch().await {
                if progress_svg_new != progress_svg.get_untracked() {
                    progress_svg_set.set(progress_svg_new);
                }
                if outcome_svg_new != outcome_svg.get_untracked() {
                    outcome_svg_set.set(outcome_svg_new);
                }
            }

            TimeoutFuture::new(250).await;
        }
    });

    view! {
        <div class="flex items-center justify-center">
            <div inner_html=move || progress_svg.get()></div>
            <div inner_html=move || outcome_svg.get()></div>
        </div>
    }
}

/// Returns the progress and outcome SVGs of the latest command execution.
#[server]
async fn svgs_fetch() -> Result<Option<(String, String)>, ServerFnError> {
    use std::sync::{Arc, Mutex};

    use peace_cmd_model::CmdExecutionId;
    use peace_webi_model::{FlowOutcomeDiagrams, FlowProgressDiagrams};

    let cmd_execution_id = leptos::prelude::use_context::<Arc<Mutex<Option<CmdExecutionId>>>>();
    let flow_progress_diagrams =
        leptos::prelude::use_context::<FlowProgressDiagrams<CmdExecutionId>>();
    let flow_outcome_diagrams =
        leptos::prelude::use_context::<FlowOutcomeDiagrams<CmdExecutionId>>();

    if let Some(((cmd_execution_id, flow_progress_diagrams), flow_outcome_diagrams)) =
        cmd_execution_id
            .zip(flow_progress_diagrams)
            .zip(flow_outcome_diagrams)
    {
        let cmd_execution_id = cmd_execution_id.lock().ok().as_deref().copied().flatten();
        let flow_progress_diagrams = flow_progress_diagrams.lock().ok();

        let progress_svg = cmd_execution_id.zip(flow_progress_diagrams).and_then(
            |(cmd_execution_id, flow_progress_diagrams)| {
                flow_progress_diagrams
                    .get(&cmd_execution_id)
                    .map(|flow_diagram| flow_diagram.svg.clone())
            },
        );

        let flow_outcome_diagrams = flow_outcome_diagrams.lock().ok();
        let outcome_svg = cmd_execution_id.zip(flow_outcome_diagrams).and_then(
            |(cmd_execution_id, flow_outcome_diagrams)| {
                flow_outcome_diagrams
                    .get(&cmd_execution_id)
                    .map(|flow_diagram| flow_diagram.svg.clone())
            },
        );

        let svgs = progress_svg.zip(outcome_svg);
        Ok(svgs)
    } else {
        Ok(None)
    }
}
