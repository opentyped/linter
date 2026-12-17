//! Keeping an index as the code is while that changes.

use std::{
    path::PathBuf,
    sync::mpsc::{RecvTimeoutError, channel},
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use notify::{Event, RecursiveMode, Watcher as _, recommended_watcher};
use store::Store;

use crate::Index;

/// How long nothing has to change before it is read: who saves many files does so at once.
const QUIET: Duration = Duration::from_millis(200);

/// How long it is waited for that at most: something may always be written, as what a build makes.
const MOST: Duration = Duration::from_secs(1);

impl Index {
    /// Has it know the code whenever that changes, for as long as `told`, which is told each time, says so.
    ///
    /// # Errors
    ///
    /// When the system does not say what changes, or the code cannot be read.
    pub fn watch(&self, mut told: impl FnMut() -> bool) -> Result<()> {
        let (tell, changes) = channel();
        let mut watcher = recommended_watcher(tell)?;
        watcher.watch(&self.folder.root, RecursiveMode::Recursive)?;
        // What changed before anybody watched.
        if self.sync()? && !told() {
            return Ok(());
        }
        loop {
            // What fails to be said may have been a change of the code.
            let first = changes.recv().context("nothing says what changes any more")?;
            let is = |said: notify::Result<Event>| said.map_or(true, |event| self.is_code(&event));
            let mut is_code = is(first);
            let end = Instant::now() + MOST;
            while Instant::now() < end {
                match changes.recv_timeout(QUIET) {
                    Ok(next) => is_code |= is(next),
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return Ok(()),
                }
            }
            if is_code && self.sync()? && !told() {
                return Ok(());
            }
        }
    }

    /// Whether `event` may be of the code: not when it is of Git's own, or of what is written here.
    fn is_code(&self, event: &Event) -> bool {
        let own = self.home.join(Store::FILE);
        let own = own.to_string_lossy().into_owned();
        let is = |path: &PathBuf| {
            let inside = path.strip_prefix(&self.folder.root).unwrap_or(path);
            !inside.starts_with(".git") && !path.to_string_lossy().starts_with(&own)
        };
        event.paths.iter().any(is)
    }
}
