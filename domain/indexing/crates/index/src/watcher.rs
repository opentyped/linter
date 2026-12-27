use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, recommended_watcher};

use crate::{Index, storage::Storage};

const QUIET: Duration = Duration::from_millis(200);
const LIMIT: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_secs(2);

/// Keeps a repository index current while a listener is interested.
pub struct Watcher<'a> {
    index: &'a Index,
    source: Source,
    changes: Receiver<Instant>,
}

enum Source {
    Native { _system: RecommendedWatcher },
    Timer { _sender: SyncSender<Instant> },
}

impl<'a> Watcher<'a> {
    /// Watches the repository of `index`, refreshing periodically if native startup fails.
    ///
    /// # Errors
    ///
    /// When the repository directory is no longer accessible.
    pub fn new(index: &'a Index) -> Result<Self> {
        let root = &index.root.directory;
        let (sender, changes) = sync_channel(1);
        let report = notifications(root.clone(), index.storage.clone(), sender.clone());
        let native = recommended_watcher(report).and_then(|mut watcher| {
            watcher.watch(root, RecursiveMode::Recursive)?;
            Ok(watcher)
        });
        let source = match native {
            Ok(watcher) => Source::Native { _system: watcher },
            Err(error) => {
                ensure!(root.is_dir(), error);
                Source::Timer { _sender: sender }
            }
        };
        Ok(Self { index, source, changes })
    }

    /// Notify `listener` after each published snapshot until it returns false or the watch closes.
    /// An aborted refresh retries after settling, even when no further events arrive.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or `listener` fails.
    pub fn run(&self, mut listener: impl FnMut() -> Result<bool>) -> Result<()> {
        loop {
            let pending = match self.index.refresh() {
                Ok(published) => {
                    if published && !listener()? {
                        return Ok(());
                    }
                    self.wait()
                }
                Err(error) if interrupted(&error) => retry(&self.changes),
                Err(error) => return Err(error),
            };
            if !pending {
                return Ok(());
            }
        }
    }

    fn wait(&self) -> bool {
        match self.source {
            Source::Native { .. } => {
                self.changes.recv().is_ok_and(|first| settle(&self.changes, first))
            }
            Source::Timer { .. } => {
                !matches!(self.changes.recv_timeout(POLL), Err(RecvTimeoutError::Disconnected))
            }
        }
    }
}

fn retry(changes: &Receiver<Instant>) -> bool {
    let first = changes.try_recv().unwrap_or_else(|_| Instant::now());
    settle(changes, first)
}

fn notifications(
    root: PathBuf,
    storage: Storage,
    sender: SyncSender<Instant>,
) -> impl Fn(notify::Result<Event>) {
    move |event: notify::Result<Event>| {
        if event.map_or(true, |event| relevant(&root, &storage, &event)) {
            // Full means a whole-tree refresh is pending. Disconnected means the watcher stopped.
            let _pending_or_closed = sender.try_send(Instant::now());
        }
    }
}

fn relevant(root: &Path, storage: &Storage, event: &Event) -> bool {
    event.need_rescan()
        || event.paths.is_empty()
        || event.paths.iter().any(|path| {
            let inside = path.strip_prefix(root).unwrap_or(path);
            !inside.starts_with(".git") && !storage.holds(inside)
        })
}

fn interrupted(error: &anyhow::Error) -> bool {
    error.downcast_ref::<error::Error>().is_some_and(|cause| cause.kind == error::Kind::Aborted)
}

// Measure the deadline from the first notification, including time spent finishing a previous refresh.
fn settle(changes: &Receiver<Instant>, first: Instant) -> bool {
    while let Some(left) = LIMIT.checked_sub(first.elapsed()) {
        match changes.recv_timeout(left.min(QUIET)) {
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::Flag;

    #[test]
    fn rescan_overrides_missing_or_ignored_paths() {
        let root = Path::new("repo");
        let storage = Storage::arch(root);
        let rescan = Event::default().set_flag(Flag::Rescan);
        assert!(relevant(root, &storage, &rescan));
        assert!(relevant(root, &storage, &rescan.add_path(root.join(".git/index"))));
        assert!(relevant(root, &storage, &Event::default()));
    }

    #[test]
    fn a_file_sharing_the_database_prefix_still_wakes_the_watcher() {
        let root = Path::new("repo");
        let storage = Storage::arch(root);
        let changed = |file| relevant(root, &storage, &Event::default().add_path(root.join(file)));
        assert!(changed("arch/arch.db_helpers.py"));
        assert!(!changed("arch/arch.db.apply"));
        assert!(!changed("arch/arch.db.proposal.53.tmp"));
    }

    #[test]
    fn a_burst_leaves_one_pending_refresh_and_edits_can_wake_the_next() -> Result<()> {
        let root = Path::new("repo");
        let (sender, changes) = sync_channel(1);
        let report = notifications(root.to_owned(), Storage::arch(root), sender);
        let ignored = Event::default()
            .add_path(root.join(".git/index"))
            .add_path(root.join("arch/arch.db-wal"));
        report(Ok(ignored.clone()));
        assert_eq!(changes.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty));
        let rename = ignored.add_path(root.join("main.rs"));
        for _ in 0..10_000 {
            report(Ok(rename.clone()));
        }
        assert_eq!(changes.try_iter().count(), 1);
        report(Ok(Event::default().set_flag(Flag::Rescan)));
        changes.try_recv()?;
        report(Err(notify::Error::generic("watch interrupted")));
        changes.try_recv()?;
        Ok(())
    }

    #[test]
    fn an_expired_burst_does_not_consume_the_next_edit() -> Result<()> {
        let (sender, changes) = sync_channel(1);
        let now = Instant::now();
        sender.try_send(now)?;
        let expired = now.checked_sub(LIMIT).ok_or_else(|| anyhow::anyhow!("clock too recent"))?;
        assert!(settle(&changes, expired));
        assert_eq!(changes.try_recv()?, now);
        drop(sender);
        assert!(!settle(&changes, Instant::now()));
        Ok(())
    }
}
