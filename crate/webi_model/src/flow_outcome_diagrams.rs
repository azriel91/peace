use std::ops::{Deref, DerefMut};

use crate::FlowDiagrams;

/// Shared memory for `Map<CmdExecId, FlowDiagram>`.
///
/// This is intended to be used for example / actual outcome diagrams.
#[derive(Clone, Debug)]
pub struct FlowOutcomeDiagrams<K>(FlowDiagrams<K>);

impl<K> FlowOutcomeDiagrams<K> {
    /// Returns a new `FlowOutcomeDiagrams` map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the underlying `FlowDiagrams<K>`.
    pub fn into_inner(self) -> FlowDiagrams<K> {
        self.0
    }
}

impl<K> Deref for FlowOutcomeDiagrams<K> {
    type Target = FlowDiagrams<K>;

    fn deref(&self) -> &FlowDiagrams<K> {
        &self.0
    }
}

impl<K> DerefMut for FlowOutcomeDiagrams<K> {
    fn deref_mut(&mut self) -> &mut FlowDiagrams<K> {
        &mut self.0
    }
}

impl<K> Default for FlowOutcomeDiagrams<K> {
    fn default() -> Self {
        Self(Default::default())
    }
}
