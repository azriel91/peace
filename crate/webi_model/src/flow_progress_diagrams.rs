use std::ops::{Deref, DerefMut};

use crate::FlowDiagrams;

/// Shared memory for `Map<CmdExecId, FlowDiagram>`.
///
/// This is intended to be used for progress diagrams.
#[derive(Clone, Debug)]
pub struct FlowProgressDiagrams<K>(FlowDiagrams<K>);

impl<K> FlowProgressDiagrams<K> {
    /// Returns a new `FlowProgressDiagrams` map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the underlying `FlowDiagrams<K>`.
    pub fn into_inner(self) -> FlowDiagrams<K> {
        self.0
    }
}

impl<K> Deref for FlowProgressDiagrams<K> {
    type Target = FlowDiagrams<K>;

    fn deref(&self) -> &FlowDiagrams<K> {
        &self.0
    }
}

impl<K> DerefMut for FlowProgressDiagrams<K> {
    fn deref_mut(&mut self) -> &mut FlowDiagrams<K> {
        &mut self.0
    }
}

impl<K> Default for FlowProgressDiagrams<K> {
    fn default() -> Self {
        Self(Default::default())
    }
}
