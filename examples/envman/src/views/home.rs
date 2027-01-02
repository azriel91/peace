use dioxus::{
    html::{div::div, h1::h1},
    prelude::{
        component, dioxus_signals, dioxus_vdom, html, rsx, use_signal, Element, WritableExt,
    },
};
use peace::webi_components::{FlowGraph, FlowGraphCurrent};

use crate::{
    cmd_exec_request::CmdExecRequest,
    components::{CmdExecButton, TabLabel},
};

/// Tabs on the [`Home`] page.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HomeTab {
    /// Diagrams of what the environment looks like once deployed.
    Example,
    /// Buttons to run commands, and diagrams of the latest command execution.
    Current,
}

/// Page that shows the environment, and deploys / cleans it.
#[component]
pub fn Home() -> Element {
    let mut home_tab = use_signal(|| HomeTab::Example);
    let home_tab_selected = home_tab();

    // Only the selected tab is rendered, because the styles within each
    // diagram's SVG apply to the whole page, and override classes that hide
    // elements.
    let tab_content = match home_tab_selected {
        HomeTab::Example => rsx! {
            FlowGraph {}
        },
        HomeTab::Current => rsx! {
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
        },
    };

    rsx! {
        div {
            h1 { "Environment" }

            TabLabel {
                label: "Environment Example",
                selected: home_tab_selected == HomeTab::Example,
                on_select: move |()| home_tab.set(HomeTab::Example),
            }
            TabLabel {
                label: "Current",
                selected: home_tab_selected == HomeTab::Current,
                on_select: move |()| home_tab.set(HomeTab::Current),
            }

            // Keeps the tab's content below the row of tab labels.
            div { {tab_content} }
        }
    }
}
