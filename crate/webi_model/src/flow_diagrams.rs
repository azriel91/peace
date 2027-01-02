use std::{
    collections::HashMap,
    ops::{Deref, DerefMut},
    sync::{Arc, Mutex},
};

use crate::FlowDiagram;

/// Shared memory for `Map<CmdExecId, FlowDiagram>`.
///
/// This may be used for example/actual outcome state.
#[derive(Clone, Debug)]
pub struct FlowDiagrams<K>(Arc<Mutex<HashMap<K, FlowDiagram>>>);

impl<K> FlowDiagrams<K> {
    /// Returns a new `FlowDiagrams` map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the underlying `Arc<Mutex<HashMap<K, FlowDiagram>>>`.
    pub fn into_inner(self) -> Arc<Mutex<HashMap<K, FlowDiagram>>> {
        self.0
    }
}

impl<K> Deref for FlowDiagrams<K> {
    type Target = Arc<Mutex<HashMap<K, FlowDiagram>>>;

    fn deref(&self) -> &Arc<Mutex<HashMap<K, FlowDiagram>>> {
        &self.0
    }
}

impl<K> DerefMut for FlowDiagrams<K> {
    fn deref_mut(&mut self) -> &mut Arc<Mutex<HashMap<K, FlowDiagram>>> {
        &mut self.0
    }
}

impl<K> Default for FlowDiagrams<K> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(HashMap::new())))
    }
}
