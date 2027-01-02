#[cfg(feature = "server")]
use dioxus::prelude::dioxus_server;
use dioxus::{
    fullstack::post,
    html::{button::button, events::EventsExtension, GlobalAttributesExtension},
    prelude::{
        component, dioxus_fullstack, dioxus_signals, dioxus_vdom, html, rsx, Element, Props,
        ServerFnError,
    },
};

use crate::cmd_exec_request::CmdExecRequest;

/// Button that requests a command execution when clicked.
#[component]
pub fn CmdExecButton(cmd_exec_request: CmdExecRequest, label: &'static str) -> Element {
    rsx! {
        button {
            class: "\
                border \
                rounded \
                px-4 \
                py-3 \
                text-base \
                text-slate-900 \
                \
                border-slate-400 \
                bg-gradient-to-b \
                from-slate-200 \
                to-slate-300 \
                \
                hover:border-slate-300 \
                hover:from-slate-100 \
                hover:to-slate-200 \
                \
                active:border-slate-500 \
                active:from-slate-300 \
                active:to-slate-400 \
                ",
            onclick: move |_| {
                let cmd_exec_request = cmd_exec_request.clone();
                async move {
                    if let Err(error) = cmd_exec_request_send(cmd_exec_request).await {
                        dioxus::logger::tracing::error!("Failed to request command: {error}");
                    }
                }
            },
            "{label}"
        }
    }
}

/// Sends a request to run a command.
#[post(
    "/api/envman/cmd_exec_request",
    cmd_exec_request_tx: dioxus::server::axum::Extension<
        tokio::sync::mpsc::Sender<CmdExecRequest>,
    >
)]
async fn cmd_exec_request_send(cmd_exec_request: CmdExecRequest) -> Result<(), ServerFnError> {
    cmd_exec_request_tx
        .try_send(cmd_exec_request)
        .map_err(|error| {
            let message = error.to_string();
            ServerFnError::new(message)
        })
}
