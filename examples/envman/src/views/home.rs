use dioxus::{
    html::{div::div, h1::h1, GlobalAttributesExtension},
    prelude::{component, dioxus_signals, dioxus_vdom, html, rsx, Element},
};
use peace::webi_components::{FlowGraph, FlowGraphCurrent};

use crate::{
    cmd_exec_request::CmdExecRequest,
    components::{CmdExecButton, TabLabel},
};

/// Page that shows the environment, and deploys / cleans it.
#[component]
pub fn Home() -> Element {
    rsx! {
        div {
            h1 { "Environment" }

            TabLabel {
                tab_group_name: "environment_tabs",
                tab_id: "tab_environment_example",
                label: "Environment Example",
                checked: true,
            }
            TabLabel {
                tab_group_name: "environment_tabs",
                tab_id: "tab_environment_current",
                label: "Current",
            }

            div {
                class: "\
                    invisible \
                    clear-both \
                    h-0 \
                    peer-checked/tab_environment_example:visible \
                    peer-checked/tab_environment_example:h-full \
                    ",
                FlowGraph {}
            }

            div {
                class: "\
                    invisible \
                    clear-both \
                    h-0 \
                    peer-checked/tab_environment_current:visible \
                    peer-checked/tab_environment_current:h-full \
                    ",
                CmdExecButton {
                    cmd_exec_request: CmdExecRequest::Discover,
                    label: "\u{1F5FA}\u{FE0F} Discover",
                }
                CmdExecButton {
                    cmd_exec_request: CmdExecRequest::Ensure,
                    label: "\u{1F680} Deploy",
                }
                CmdExecButton {
                    cmd_exec_request: CmdExecRequest::Clean,
                    label: "\u{1F9F9} Clean",
                }
                FlowGraphCurrent {}
            }
        }
    }
}
