use std::{
    iter,
    path::PathBuf,
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    time::{Duration, Instant},
};

use anyhow::Result;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, recommended_watcher};

use crate::Index;

/// How long nothing has to come on disk for a burst of changes to be over: who saves many files does so at once.
const QUIET: Duration = Duration::from_millis(200);

/// How long a burst of changes on disk is waited for at most: something may always be written, as what a build
/// makes.
const LIMIT: Duration = Duration::from_secs(1);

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
    /// When the code cannot be read, or `listener` fails.
    pub fn run(&self, mut listener: impl FnMut() -> Result<bool>) -> Result<()> {
        // What changed before anybody watched.
        if self.index.refresh()? && !listener()? {
            return Ok(());
        }
        loop {
            let Ok(first) = self.changes.recv() else { return Ok(()) };
            let Some(more) = settle(&self.changes) else { return Ok(()) };
            // What fails to be said may have been a change of the code.
            let is = |said: notify::Result<Event>| said.map_or(true, |event| self.is_code(&event));
            if iter::once(first).chain(more).any(is) && self.index.refresh()? && !listener()? {
                return Ok(());
            }
        }
    }

    /// Whether `event` may be of the code: not when it is of Git's own, or of the index.
    fn is_code(&self, event: &Event) -> bool {
        let is = |path: &PathBuf| {
            let inside = path.strip_prefix(&self.index.root.directory).unwrap_or(path);
            !inside.starts_with(".git") && !self.index.storage.holds(&inside.to_string_lossy())
        };
        event.paths.iter().any(is)
    }
}

/// What else comes on `changes` until the burst is over: until nothing came for [`QUIET`], or for [`LIMIT`] since
/// it began; none when nothing says what changes any more.
fn settle<T>(changes: &Receiver<T>) -> Option<Vec<T>> {
    let (mut more, end) = (Vec::new(), Instant::now() + LIMIT);
    // Never past the end: who writes all the time holds it back no further.
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        match changes.recv_timeout(left.min(QUIET)) {
            Ok(next) => more.push(next),
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
    Some(more)
}
