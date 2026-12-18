mod debounce;

use std::{
    iter,
    path::PathBuf,
    sync::mpsc::{Receiver, channel},
};

use anyhow::Result;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, recommended_watcher};

use self::debounce::Debounce;
use crate::Index;

/// A watch of the files of a repository, which keeps its index as the code is.
pub struct Watcher<'a> {
    index: &'a Index,
    /// What the system says changes, one by one.
    changes: Receiver<notify::Result<Event>>,
    /// What says it: it is told no more once dropped.
    _system: RecommendedWatcher,
}

impl<'a> Watcher<'a> {
    /// One of the repository of `index`, which watches from now on.
    ///
    /// # Errors
    ///
    /// When the system does not say what changes.
    pub fn new(index: &'a Index) -> Result<Self> {
        let (tell, changes) = channel();
        let mut system = recommended_watcher(tell)?;
        system.watch(&index.root.directory, RecursiveMode::Recursive)?;
        Ok(Self { index, changes, _system: system })
    }

    /// Has the index know the code whenever that changes, for as long as `listener`, which is told each time it
    /// was read, says so, and something says what changes.
    ///
    /// # Errors
    ///
    /// When the code cannot be read.
    pub fn run(&self, mut listener: impl FnMut() -> bool) -> Result<()> {
        // What changed before anybody watched.
        if self.index.refresh()? && !listener() {
            return Ok(());
        }
        loop {
            let Ok(first) = self.changes.recv() else { return Ok(()) };
            let Some(more) = Debounce::DISK.settle(&self.changes) else { return Ok(()) };
            // What fails to be said may have been a change of the code.
            let is = |said: notify::Result<Event>| said.map_or(true, |event| self.is_code(&event));
            if iter::once(first).chain(more).any(is) && self.index.refresh()? && !listener() {
                return Ok(());
            }
        }
    }

    /// Whether `event` may be of the code: not when it is of Git's own, or of the index.
    fn is_code(&self, event: &Event) -> bool {
        let is = |path: &PathBuf| {
            let inside = path.strip_prefix(&self.index.root.directory).unwrap_or(path);
            !inside.starts_with(".git") && !self.index.location.holds(&inside.to_string_lossy())
        };
        event.paths.iter().any(is)
    }
}
