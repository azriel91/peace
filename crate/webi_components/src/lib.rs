#![allow(non_snake_case)] // Components are all PascalCase.

//! Web interface components for the peace automation framework.

pub use crate::{flow_graph::FlowGraph, flow_graph_current::FlowGraphCurrent, webi_head::WebiHead};

mod flow_graph;
mod flow_graph_current;
mod webi_head;
