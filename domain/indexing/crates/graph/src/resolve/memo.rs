//! What was worked out already.

use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Mutex, PoisonError},
};

use lang::Binding;

/// What was worked out already, by file: what is in one is asked of by one thread, for every use of a name.
pub(crate) struct Memo<K, V>(Vec<Mutex<HashMap<K, V>>>);

impl<K: Hash + Eq, V: Clone> Memo<K, V> {
    /// One for `files` files.
    pub(crate) fn new(files: usize) -> Self {
        Self((0..files).map(|_| Mutex::default()).collect())
    }

    /// What `key` came to in `file`, when it was worked out.
    pub(crate) fn get(&self, file: u32, key: &K) -> Option<V> {
        self.of(file).get(key).cloned()
    }

    /// That `key` came to `value` in `file`.
    pub(crate) fn keep(&self, file: u32, key: K, value: V) {
        self.of(file).insert(key, value);
    }

    /// What `key` came to in `file`: what `work` makes of it, the first time.
    pub(crate) fn get_or(&self, file: u32, key: K, work: impl FnOnce() -> V) -> V {
        if let Some(known) = self.get(file, &key) {
            return known;
        }
        let made = work();
        self.keep(file, key, made.clone());
        made
    }

    fn of(&self, file: u32) -> std::sync::MutexGuard<'_, HashMap<K, V>> {
        self.0[file as usize].lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Which import `binding` is: where it is kept.
pub(crate) fn kept(binding: &Binding) -> usize {
    std::ptr::from_ref(binding).addr()
}

/// The imports of everything that may give a name, by where they are kept, and the name.
pub(crate) type GlobKey = (Vec<usize>, Vec<String>);
