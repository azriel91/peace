//! Web server that shows the environment, and deploys / cleans it.

use std::net::SocketAddr;

use futures::FutureExt;
use peace::{
    cli::output::CliOutput,
    cmd_ctx::CmdCtxSpsfFields,
    cmd_model::CmdOutcome,
    rt::cmds::{ApplyStoredStateSync, CleanCmd, EnsureCmd, StatesDiscoverCmd},
    webi::output::{CmdExecSpawnCtx, FlowWebiFns, WebiOutput, WebiServer},
};

use crate::{
    app::App,
    cmd_exec_request::CmdExecRequest,
    cmds::{CmdOpts, EnvCmd},
    flows::EnvDeployFlow,
    model::EnvManError,
    output,
};

/// Runs the `envman` web server.
#[derive(Debug)]
pub struct EnvmanWebServer;

impl EnvmanWebServer {
    /// Starts the web server.
    ///
    /// The working directory must contain a profile, which `envman init`
    /// creates.
    ///
    /// # Parameters
    ///
    /// * `socket_addr`: IP address and port to listen on, e.g.
    ///   `127.0.0.1:7890`. `None` uses the `IP` and `PORT` environment
    ///   variables, which default to `127.0.0.1:8080`.
    pub async fn start(socket_addr: Option<SocketAddr>) -> Result<(), EnvManError> {
        let flow = EnvDeployFlow::flow()
            .await
            .expect("Failed to instantiate EnvDeployFlow.");

        let flow_webi_fns = FlowWebiFns {
            flow,
            outcome_input_diagram_fn: Box::new(|webi_output, outcome_input_diagram_gen| {
                async move {
                    let cmd_ctx = EnvCmd::cmd_ctx(webi_output)
                        .await
                        .expect("Expected CmdCtx to be successfully constructed.");

                    // TODO: consolidate the `flow` above with this?
                    let CmdCtxSpsfFields {
                        flow,
                        params_specs,
                        mapping_fn_reg,
                        resources,
                        ..
                    } = cmd_ctx.fields();

                    outcome_input_diagram_gen(flow, params_specs, mapping_fn_reg, resources)
                }
                .boxed_local()
            }),
            cmd_exec_spawn_fn: Box::new(|webi_output, cmd_exec_request| {
                let cmd_exec_task =
                    Self::cmd_exec_task(webi_output, cmd_exec_request).boxed_local();

                CmdExecSpawnCtx {
                    interrupt_tx: None,
                    cmd_exec_task,
                }
            }),
        };

        WebiServer::start(socket_addr, App, flow_webi_fns).await?;

        Ok(())
    }

    /// Runs the command that the web page requested.
    async fn cmd_exec_task(mut webi_output: WebiOutput, cmd_exec_request: CmdExecRequest) {
        let mut cli_output = CliOutput::builder().build();
        let cli_output = &mut cli_output;

        let (cmd_error, item_errors) = match cmd_exec_request {
            CmdExecRequest::Discover => {
                eprintln!("Running discover.");
                let result = EnvCmd::run(&mut webi_output, CmdOpts::default(), |cmd_ctx| {
                    async { StatesDiscoverCmd::current_and_goal(cmd_ctx).await }.boxed_local()
                })
                .await;

                match result {
                    Ok(cmd_outcome) => {
                        if let CmdOutcome::ItemError { errors, .. } = cmd_outcome {
                            (None, Some(errors))
                        } else {
                            (None, None)
                        }
                    }
                    Err(error) => (Some(error), None),
                }
            }
            CmdExecRequest::Ensure => {
                eprintln!("Running ensure.");
                let result = EnvCmd::run(&mut webi_output, CmdOpts::default(), |cmd_ctx| {
                    async { EnsureCmd::exec_with(cmd_ctx, ApplyStoredStateSync::Current).await }
                        .boxed_local()
                })
                .await;

                match result {
                    Ok(cmd_outcome) => {
                        if let CmdOutcome::ItemError { errors, .. } = cmd_outcome {
                            (None, Some(errors))
                        } else {
                            (None, None)
                        }
                    }
                    Err(error) => (Some(error), None),
                }
            }
            CmdExecRequest::Clean => {
                eprintln!("Running clean.");
                let result = EnvCmd::run(&mut webi_output, CmdOpts::default(), |cmd_ctx| {
                    async { CleanCmd::exec_with(cmd_ctx, ApplyStoredStateSync::Current).await }
                        .boxed_local()
                })
                .await;

                match result {
                    Ok(cmd_outcome) => {
                        if let CmdOutcome::ItemError { errors, .. } = cmd_outcome {
                            (None, Some(errors))
                        } else {
                            (None, None)
                        }
                    }
                    Err(error) => (Some(error), None),
                }
            }
        };

        if let Some(cmd_error) = cmd_error {
            let _ = output::errors_present(cli_output, &[cmd_error]).await;
        }
        if let Some(item_errors) = item_errors.as_ref() {
            let _ = output::item_errors_present(cli_output, item_errors).await;
        }
    }
}
