//! What was looked up already.

use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, PoisonError},
};

use lang::Binding;

use crate::found::Found;

/// By file: what is in one is asked of by one thread, and for every use of a name.
pub(crate) struct Memory {
    /// What names came to with everything of something.
    opened: Vec<Mutex<HashMap<Opened, Option<Found>>>>,
    /// What imports of everything are of, by where each is kept.
    sources: Vec<Mutex<HashMap<usize, Vec<String>>>>,
}

impl Memory {
    pub(crate) fn new(files: usize) -> Self {
        let sources = (0..files).map(|_| Mutex::default()).collect();
        Self { opened: (0..files).map(|_| Mutex::default()).collect(), sources }
    }

    /// What `key` came to in `file`: what `find` finds, the first time.
    pub(crate) fn opened(
        &self,
        file: u32,
        key: Opened,
        find: impl FnOnce() -> Option<Found>,
    ) -> Option<Found> {
        let known = &self.opened[file as usize];
        let known = || known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = known().get(&key) {
            return found.clone();
        }
        let found = find();
        known().insert(key, found.clone());
        found
    }

    pub(crate) fn source(&self, file: u32, open: usize) -> Option<Vec<String>> {
        let known = self.sources[file as usize].lock().unwrap_or_else(PoisonError::into_inner);
        known.get(&open).cloned()
    }

    pub(crate) fn keep_source(&self, file: u32, open: usize, name: Vec<String>) {
        let known = &self.sources[file as usize];
        known.lock().unwrap_or_else(PoisonError::into_inner).insert(open, name);
    }
}

/// Where a search through what files pass on was already.
#[derive(Default)]
pub(crate) struct Trail {
    pub(crate) places: HashSet<(u32, Vec<String>)>,
    opened: HashSet<usize>,
}

impl Trail {
    /// Whether `open`, an import of everything, is not being looked through yet. What is in it
    /// by a longer name is not: it would be asked what its own path is.
    pub(crate) fn open(&mut self, open: &Binding) -> bool {
        self.opened.insert(kept(open))
    }
}

/// Which import `binding` is: where it is kept.
pub(crate) fn kept(binding: &Binding) -> usize {
    std::ptr::from_ref(binding).addr()
}

/// The imports of everything that may give a name, by where they are kept, and the name.
pub(crate) type Opened = (Vec<usize>, Vec<String>);
