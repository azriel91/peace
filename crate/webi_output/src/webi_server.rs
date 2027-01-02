use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

use dioxus::{
    prelude::Element,
    server::{
        axum::{self, Extension, Router},
        DioxusRouterExt, ServeConfig,
    },
};
use futures::stream::{self, StreamExt, TryStreamExt};
use peace_cmd_model::CmdExecutionId;
use peace_flow_model::FlowId;
use peace_webi_model::{WebUiUpdate, WebiError};
use tokio::{io::AsyncWriteExt, sync::mpsc};
use tower_http::services::ServeDir;

use crate::{
    flow_diagrams_updater::FlowDiagramsUpdater, CmdExecSpawnCtx, CmdExecToWebiCtx, FlowWebiFns,
    WebiOutput,
};

#[cfg(feature = "item_interactions")]
use crate::OutcomeDiagramCalculator;
#[cfg(feature = "item_interactions")]
use peace_webi_model::OutcomeDiagramVariant;

#[cfg(feature = "output_progress")]
use std::collections::HashMap;

#[cfg(feature = "output_progress")]
use peace_progress_model::CmdBlockItemInteractionType;

#[cfg(feature = "output_progress")]
use crate::ProgressDiagramCalculator;

/// Maximum number of `CmdExecReqT`s to queue up.
const CMD_EXEC_REQUEST_CHANNEL_LIMIT: usize = 1024;

/// Web server that runs the following work:
///
/// * UI rendering with `dioxus`.
/// * `CmdExecution` through receiving requests from server functions.
/// * Updating the state that server functions return to the web page.
#[derive(Debug)]
pub struct WebiServer;

impl WebiServer {
    /// Starts the web server.
    ///
    /// ## Parameters
    ///
    /// * `socket_addr`: IP address and port to listen on, e.g. `127.0.0.1:7890`.
    /// * `app`: Top level component of the web application.
    /// * `flow_webi_fns`: Functions to calculate diagrams and execute commands.
    ///
    /// Server functions in `app` may extract a
    /// `dioxus::server::axum::Extension<mpsc::Sender<CmdExecReqT>>` to request
    /// command executions.
    pub async fn start<E, CmdExecReqT>(
        socket_addr: Option<SocketAddr>,
        app: fn() -> Element,
        flow_webi_fns: FlowWebiFns<E, CmdExecReqT>,
    ) -> Result<(), WebiError>
    where
        E: 'static,
        CmdExecReqT: Send + 'static,
    {
        let cmd_exec_to_webi_ctx = CmdExecToWebiCtx::default();
        let (cmd_exec_request_tx, cmd_exec_request_rx) =
            mpsc::channel::<CmdExecReqT>(CMD_EXEC_REQUEST_CHANNEL_LIMIT);

        let flow_id = flow_webi_fns.flow.flow_id().clone();
        let webi_server_task = Self::dioxus_server_start(
            socket_addr,
            app,
            cmd_exec_request_tx,
            cmd_exec_to_webi_ctx.clone(),
            flow_id,
        );
        let cmd_execution_listener_task = Self::cmd_execution_listener(
            cmd_exec_request_rx,
            cmd_exec_to_webi_ctx,
            flow_webi_fns,
        );

        tokio::try_join!(webi_server_task, cmd_execution_listener_task).map(|((), ())| ())
    }

    async fn cmd_execution_listener<E, CmdExecReqT>(
        mut cmd_exec_request_rx: mpsc::Receiver<CmdExecReqT>,
        cmd_exec_to_webi_ctx: CmdExecToWebiCtx,
        flow_webi_fns: FlowWebiFns<E, CmdExecReqT>,
    ) -> Result<(), WebiError>
    where
        E: 'static,
        CmdExecReqT: Send + 'static,
    {
        // TODO:
        //
        // 1. Listen for params specs
        // 2. Instantiate `CmdCtx`
        // 3. Calculate example `InputDiagram`s
        // 4. Insert into `FlowDiagrams`.
        let FlowWebiFns {
            flow,
            outcome_input_diagram_fn,
            cmd_exec_spawn_fn,
        } = flow_webi_fns;
        let outcome_input_diagram_fn = &outcome_input_diagram_fn;
        #[cfg(feature = "output_progress")]
        let item_count = flow.graph().node_count();

        let CmdExecToWebiCtx {
            flow_progress_example_diagrams,
            flow_progress_actual_diagrams,
            flow_outcome_example_diagrams,
            flow_outcome_actual_diagrams,
            mut cmd_exec_interrupt_txs,
            cmd_execution_id: cmd_execution_id_arc,
        } = cmd_exec_to_webi_ctx;

        // TODO: remove this mock?
        // Should we have one WebiOutput for the whole server? doesn't seem right.
        let (web_ui_update_tx, _web_ui_update_rx) = mpsc::channel(128);
        let mut webi_output_mock = WebiOutput::new(web_ui_update_tx);
        let flow_spec_info = flow.flow_spec_info();
        let flow_progress_example_input_diagram = flow_spec_info.to_progress_input_diagram();
        let flow_outcome_example_input_diagram = outcome_input_diagram_fn(
            &mut webi_output_mock,
            Box::new(|flow, params_specs, mapping_fn_reg, resources| {
                #[cfg(all(feature = "item_interactions", feature = "item_state_example"))]
                {
                    OutcomeDiagramCalculator::calculate::<E>(
                        flow,
                        params_specs,
                        mapping_fn_reg,
                        resources,
                        OutcomeDiagramVariant::Example,
                    )
                }

                #[cfg(not(all(feature = "item_interactions", feature = "item_state_example")))]
                {
                    use disposition_input_model::InputDiagram;

                    let _flow = flow;
                    let _params_specs = params_specs;
                    let _mapping_fn_reg = mapping_fn_reg;
                    let _resources = resources;

                    InputDiagram::new()
                }
            }),
        )
        .await;

        let flow_id = flow.flow_id();
                        FlowDiagramsUpdater::flow_diagram_update(
                            &flow_progress_example_diagrams,
                            flow_id.clone(),
                            flow_progress_example_input_diagram,
                        );
                        FlowDiagramsUpdater::flow_diagram_update(
                            &flow_outcome_example_diagrams,
                            flow_id.clone(),
                            flow_outcome_example_input_diagram,
                        );

        let (cmd_exec_join_handle_tx, mut cmd_exec_join_handle_rx) = mpsc::channel(128);

        let cmd_execution_starter_task = async move {
            let mut cmd_execution_id_next = CmdExecutionId::new(0u64);
            while let Some(cmd_exec_request) = cmd_exec_request_rx.recv().await {
                // Note: If we don't have a large enough buffer, we might drop updates,
                // which may mean a node appears to still be in progress when it has completed.
                let (web_ui_update_tx, web_ui_update_rx) = mpsc::channel(1024);
                let webi_output = WebiOutput::new(web_ui_update_tx);

                let webi_output_clone = webi_output.clone_without_tx();
                let CmdExecSpawnCtx {
                    interrupt_tx,
                    cmd_exec_task,
                } = cmd_exec_spawn_fn(webi_output, cmd_exec_request);

                let cmd_execution_id = cmd_execution_id_next;
                cmd_execution_id_next = CmdExecutionId::new(*cmd_execution_id + 1);

                cmd_exec_join_handle_tx
                    .send((cmd_execution_id, webi_output_clone, web_ui_update_rx))
                    .await
                    .expect("Expected `cmd_execution_receiver_task` to be running.");

                if let Some(interrupt_tx) = interrupt_tx {
                    cmd_exec_interrupt_txs.insert(cmd_execution_id, interrupt_tx);
                }

                let local_set = tokio::task::LocalSet::new();
                local_set
                    .run_until(async move {
                        let cmd_exec_join_handle = tokio::task::spawn_local(cmd_exec_task);

                        match cmd_exec_join_handle.await {
                            Ok(()) => {
                                eprintln!("`cmd_execution` completed.")
                            }
                            Err(join_error) => {
                                eprintln!(
                                    "Failed to wait for `cmd_execution` to complete. {join_error}"
                                );
                                // TODO: insert CmdExecution failed status
                            }
                        }
                    })
                    .await;
            }
        };

        let cmd_execution_receiver_task = async move {
            while let Some((cmd_execution_id, mut webi_output, mut web_ui_update_rx)) =
                cmd_exec_join_handle_rx.recv().await
            {
                if let Ok(mut cmd_execution_id_guard) = cmd_execution_id_arc.lock() {
                    *cmd_execution_id_guard = Some(cmd_execution_id);
                } else {
                    eprintln!("Unable to insert cmd_execution_id to run: {cmd_execution_id:?}");
                }

                let flow_progress_actual_diagrams = flow_progress_actual_diagrams.clone();
                let flow_outcome_actual_diagrams = flow_outcome_actual_diagrams.clone();

                #[cfg(not(feature = "output_progress"))]
                let flow_spec_info = flow_spec_info.clone();
                #[cfg(feature = "output_progress")]
                let flow_ref = &flow;

                // Update `InputDiagram`s every time `progress_update` is sent.
                let web_ui_update_task = async move {
                    // Keep track of item execution progress.
                    #[cfg(feature = "output_progress")]
                    let mut cmd_block_item_interaction_type = CmdBlockItemInteractionType::Local;
                    #[cfg(feature = "output_progress")]
                    let mut item_location_states = HashMap::with_capacity(item_count);
                    #[cfg(feature = "output_progress")]
                    let mut item_progress_statuses = HashMap::with_capacity(item_count);

                    while let Some(web_ui_update) = web_ui_update_rx.recv().await {
                        match web_ui_update {
                            #[cfg(feature = "output_progress")]
                            WebUiUpdate::CmdBlockStart {
                                cmd_block_item_interaction_type:
                                    cmd_block_item_interaction_type_next,
                            } => {
                                cmd_block_item_interaction_type =
                                    cmd_block_item_interaction_type_next;
                            }
                            #[cfg(feature = "output_progress")]
                            WebUiUpdate::ItemLocationState {
                                item_id,
                                item_location_state,
                            } => {
                                item_location_states.insert(item_id, item_location_state);
                            }
                            #[cfg(feature = "output_progress")]
                            WebUiUpdate::ItemProgressStatus {
                                item_id,
                                progress_status,
                                progress_limit: _,
                                message: _,
                            } => {
                                item_progress_statuses.insert(item_id, progress_status);
                            }
                            WebUiUpdate::Markdown { markdown_src: _ } => {
                                // TODO: render markdown on server side?
                            }
                        }

                        #[cfg(not(feature = "output_progress"))]
                        let flow_progress_actual_input_diagram =
                            flow_spec_info.to_progress_input_diagram();

                        #[cfg(feature = "output_progress")]
                        let flow_progress_actual_input_diagram =
                            ProgressDiagramCalculator::calculate(
                                flow_ref,
                                &item_progress_statuses,
                            );

                        FlowDiagramsUpdater::flow_diagram_update(
                            &flow_progress_actual_diagrams,
                            cmd_execution_id,
                            flow_progress_actual_input_diagram,
                        );

                        #[cfg(feature = "output_progress")]
                        let item_location_states_snapshot = item_location_states.clone();
                        #[cfg(feature = "output_progress")]
                        let item_progress_statuses_snapshot = item_progress_statuses.clone();

                        let flow_outcome_actual_input_diagram = outcome_input_diagram_fn(
                            &mut webi_output,
                            Box::new(move |flow, params_specs, mapping_fn_reg, resources| {
                                #[cfg(feature = "output_progress")]
                                let item_location_states = item_location_states_snapshot.clone();
                                #[cfg(feature = "output_progress")]
                                let item_progress_statuses =
                                    item_progress_statuses_snapshot.clone();

                                #[cfg(feature = "item_interactions")]
                                {
                                    OutcomeDiagramCalculator::calculate::<E>(
                                        flow,
                                        params_specs,
                                        mapping_fn_reg,
                                        resources,
                                        OutcomeDiagramVariant::Current {
                                            #[cfg(feature = "output_progress")]
                                            cmd_block_item_interaction_type,
                                            #[cfg(feature = "output_progress")]
                                            item_location_states,
                                            #[cfg(feature = "output_progress")]
                                            item_progress_statuses,
                                        },
                                    )
                                }

                                #[cfg(not(feature = "item_interactions"))]
                                {
                                    use disposition_input_model::InputDiagram;

                                    let _flow = flow;
                                    let _params_specs = params_specs;
                                    let _resources = resources;

                                    InputDiagram::new()
                                }
                            }),
                        )
                        .await;

                        FlowDiagramsUpdater::flow_diagram_update(
                            &flow_outcome_actual_diagrams,
                            cmd_execution_id,
                            flow_outcome_actual_input_diagram,
                        );
                    }
                };

                // ```rust,ignore
                // let cmd_exec_join_task = async move {
                //     match cmd_exec_join_handle.await {
                //         Ok(()) => {}
                //         Err(join_error) => {
                //             eprintln!(
                //                 "Failed to wait for `cmd_execution` to complete. {join_error}"
                //             );
                //             // TODO: insert CmdExecution failed status
                //         }
                //     }
                // };
                // ```

                // tokio::join!(web_ui_update_task, cmd_exec_join_task);

                // TODO: spawn task and go back to waiting, instead of waiting for this task, or
                // drop the txes
                web_ui_update_task.await;
            }
        };

        tokio::join!(cmd_execution_starter_task, cmd_execution_receiver_task);

        Ok(())
    }

    /// Serves the web application, and the server functions that it calls.
    ///
    /// # Parameters
    ///
    /// * `socket_addr`: IP address and port to listen on.
    /// * `app`: Top level component of the web application.
    async fn dioxus_server_start<CmdExecReqT>(
        socket_addr: Option<SocketAddr>,
        app: fn() -> Element,
        cmd_exec_request_tx: mpsc::Sender<CmdExecReqT>,
        cmd_exec_to_webi_ctx: CmdExecToWebiCtx,
        flow_id: FlowId,
    ) -> Result<(), WebiError>
    where
        CmdExecReqT: Send + 'static,
    {
        let socket_addr =
            socket_addr.unwrap_or_else(dioxus::cli_config::fullstack_address_or_localhost);

        Self::public_dir_check()?;
        Self::assets_write().await?;

        let CmdExecToWebiCtx {
            flow_progress_example_diagrams,
            flow_progress_actual_diagrams,
            flow_outcome_example_diagrams,
            flow_outcome_actual_diagrams,
            cmd_exec_interrupt_txs: _,
            cmd_execution_id,
        } = cmd_exec_to_webi_ctx;

        let serve_dir = ServeDir::new(Path::new("webi"));
        let serve_config = ServeConfig::new();
        let router = Router::new()
            // serve the `webi` directory
            .nest_service("/webi", serve_dir)
            // serve the web application and its server functions
            .serve_dioxus_application(serve_config, app)
            // state that the server functions extract
            .layer(Extension(flow_id))
            .layer(Extension(flow_progress_example_diagrams))
            .layer(Extension(flow_progress_actual_diagrams))
            .layer(Extension(flow_outcome_example_diagrams))
            .layer(Extension(flow_outcome_actual_diagrams))
            .layer(Extension(cmd_execution_id))
            .layer(Extension(cmd_exec_request_tx));

        let listener = tokio::net::TcpListener::bind(socket_addr)
            .await
            .map_err(|error| WebiError::ServerServe { socket_addr, error })?;
        let listening_message = format!("listening on http://{socket_addr}\n");
        let (Ok(()) | Err(_)) = tokio::io::stderr()
            .write_all(listening_message.as_bytes())
            .await;

        axum::serve(listener, router)
            .await
            .map_err(|error| WebiError::ServerServe { socket_addr, error })
    }

    /// Returns an error if the web application's assets do not exist.
    ///
    /// `dioxus` panics when the directory does not exist. The directory is
    /// `DIOXUS_PUBLIC_PATH` if set, and otherwise the `public` directory next
    /// to the executable, where `dx build` writes the assets.
    fn public_dir_check() -> Result<(), WebiError> {
        let public_dir = std::env::var_os("DIOXUS_PUBLIC_PATH")
            .map(PathBuf::from)
            .or_else(|| {
                let exe_path = std::env::current_exe().ok()?;
                let exe_dir = exe_path.parent()?;
                let public_dir = exe_dir.join("public");
                Some(public_dir)
            })
            .unwrap_or_default();

        if public_dir.is_dir() {
            Ok(())
        } else {
            Err(WebiError::PublicDirNotFound { public_dir })
        }
    }

    /// Writes the favicon and fonts to the `webi` directory.
    async fn assets_write() -> Result<(), WebiError> {
        stream::iter(crate::assets::ASSETS.iter())
            .map(Result::<_, WebiError>::Ok)
            .try_for_each(|(path_str, contents)| async move {
                let asset_path = Path::new(path_str);
                if let Some(parent_dir) = asset_path.parent() {
                    tokio::fs::create_dir_all(parent_dir)
                        .await
                        .map_err(|error| {
                            let asset_dir = parent_dir.to_path_buf();
                            WebiError::AssetDirCreate { asset_dir, error }
                        })?;
                }

                tokio::fs::write(asset_path, contents)
                    .await
                    .map_err(|error| {
                        let asset_path = asset_path.to_path_buf();
                        WebiError::AssetWrite { asset_path, error }
                    })?;

                Ok(())
            })
            .await
    }
}
