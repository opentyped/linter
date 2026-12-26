use std::{
    iter,
    path::PathBuf,
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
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
    source: Source,
}

enum Source {
    Native { _system: RecommendedWatcher },
    // Keep the receiver connected while only the index enumerates files, respecting ignores.
    Timer { _sender: Sender<notify::Result<Event>> },
}

impl<'a> Watcher<'a> {
    /// Watches the repository of `index`, refreshing periodically if native startup fails.
    ///
    /// # Errors
    ///
    /// When the repository directory is no longer accessible.
    pub fn new(index: &'a Index) -> Result<Self> {
        let (tell, changes) = channel();
        let root = &index.root.directory;
        let native = recommended_watcher(tell.clone()).and_then(|mut watcher| {
            watcher.watch(root, RecursiveMode::Recursive)?;
            Ok(watcher)
        });
        let source = match native {
            Ok(watcher) => Source::Native { _system: watcher },
            Err(error) => {
                ensure!(root.is_dir(), error);
                Source::Timer { _sender: tell }
            }
        };
        Ok(Self { index, changes, source })
    }

    /// Has the index know the code whenever that changes, for as long as `listener`, which is told each time it
    /// was read, says so, and something says what changes.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or `listener` fails.
    pub fn run(&self, mut listener: impl FnMut() -> Result<bool>) -> Result<()> {
        // Include changes made before the watch started.
        let mut refresh = true;
        loop {
            if refresh && self.index.refresh()? && !listener()? {
                return Ok(());
            }
            let Some(next) = self.wait() else { return Ok(()) };
            refresh = next;
        }
    }

    /// Whether the next burst or timer tick calls for a refresh. A disconnected watch ends it.
    fn wait(&self) -> Option<bool> {
        if matches!(self.source, Source::Timer { .. }) {
            return match self.changes.recv_timeout(Duration::from_secs(2)) {
                Err(RecvTimeoutError::Disconnected) => None,
                Ok(_) | Err(RecvTimeoutError::Timeout) => Some(true),
            };
        }
        let first = self.changes.recv().ok()?;
        let more = settle(&self.changes)?;
        let is = |said: notify::Result<Event>| said.map_or(true, |event| self.is_code(&event));
        Some(iter::once(first).chain(more).any(is))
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
