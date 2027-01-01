use std::{
    path::{Path, PathBuf},
    sync::Arc,
    sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, recommended_watcher};

use crate::{Index, storage::Storage};
use download::Cache;
use source::{Repository, Root};

const QUIET: Duration = Duration::from_millis(200);
const LIMIT: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_secs(2);

/// Keeps a repository index current while a listener is interested.
pub struct Watcher {
    index: Index,
    source: Source,
}

enum Source {
    Native { _system: RecommendedWatcher, changes: Receiver<Instant> },
    Timer { _sender: SyncSender<Instant>, changes: Receiver<Instant> },
}

impl Watcher {
    /// Register before the first snapshot so an edit during startup wakes the watcher.
    ///
    /// If native registration fails while the root exists, poll every two seconds.
    ///
    /// # Errors
    ///
    /// Returns an error if the repository cannot be opened, indexed or changes roots.
    pub fn new(directory: &Path, cache: &Cache) -> Result<Self> {
        let root = Root::repository(directory, Storage::has_arch)?.directory;
        let source = Source::subscribe(&root)?;
        let index = Index::open(directory, cache)?;
        ensure!(
            index.root() == root,
            error::Error::aborted("The watched project moved during startup")
        );
        Ok(Self { index, source })
    }

    /// The indexed project under observation.
    #[must_use]
    pub fn root(&self) -> &Path {
        self.index.root()
    }

    /// Notify `listener` after each published snapshot until it returns false or the watch closes.
    /// The initial snapshot does not call the listener. Return false to stop watching.
    /// An aborted refresh retries after settling, even when no further events arrive.
    ///
    /// # Errors
    ///
    /// When the code cannot be read, or `listener` fails.
    pub fn run(self, mut listener: impl FnMut() -> Result<bool>) -> Result<()> {
        let Self { index, source } = self;
        let directory = index.root.here.clone();
        let cache = index.cache.clone();
        let mut recent = Some(Arc::new(index));
        let mut pending = source.wait();
        while pending {
            pending = match Index::open_or_refresh(&directory, &cache, recent.take()) {
                Ok((index, published)) => {
                    recent = Some(index);
                    if published && !listener()? {
                        return Ok(());
                    }
                    source.wait()
                }
                Err(error) if interrupted(&error) => source.retry(),
                Err(error) => return Err(error),
            };
        }
        Ok(())
    }
}

impl Source {
    fn subscribe(root: &Path) -> Result<Self> {
        let (sender, changes) = sync_channel(1);
        let metadata = Repository::open(root)?.membership_files(root);
        // A watch can queue an edit before a later registration fails. Keep the same channel.
        match Self::native(root, &metadata, sender.clone()) {
            Ok(watcher) => Ok(Self::Native { _system: watcher, changes }),
            Err(error) => {
                ensure!(root.is_dir(), error);
                Ok(Self::Timer { _sender: sender, changes })
            }
        }
    }

    fn native(
        root: &Path,
        metadata: &[PathBuf],
        sender: SyncSender<Instant>,
    ) -> notify::Result<RecommendedWatcher> {
        let report = notifications(root.to_owned(), metadata.to_vec(), sender);
        let mut watcher = recommended_watcher(report)?;
        watcher.watch(root, RecursiveMode::Recursive)?;
        // A Git index or exclude file may be replaced outside the checkout.
        let outside =
            metadata.iter().filter_map(|path| path.parent()).filter(|dir| !dir.starts_with(root));
        for parent in outside {
            watcher.watch(parent, RecursiveMode::NonRecursive)?;
        }
        Ok(watcher)
    }

    fn retry(&self) -> bool {
        let changes = match self {
            Self::Native { changes, .. } | Self::Timer { changes, .. } => changes,
        };
        let first = changes.try_recv().unwrap_or_else(|_| Instant::now());
        settle(changes, first)
    }

    fn wait(&self) -> bool {
        match self {
            Self::Native { changes, .. } => {
                changes.recv().is_ok_and(|first| settle(changes, first))
            }
            Self::Timer { changes, .. } => {
                !matches!(changes.recv_timeout(POLL), Err(RecvTimeoutError::Disconnected))
            }
        }
    }
}

fn notifications(
    root: PathBuf,
    metadata: Vec<PathBuf>,
    sender: SyncSender<Instant>,
) -> impl Fn(notify::Result<Event>) {
    move |event: notify::Result<Event>| {
        if event.map_or(true, |event| relevant(&root, &metadata, &event)) {
            // Full means a whole-tree refresh is pending. Disconnected means the watcher stopped.
            let _pending_or_closed = sender.try_send(Instant::now());
        }
    }
}

fn relevant(root: &Path, metadata: &[PathBuf], event: &Event) -> bool {
    use notify::{
        EventKind,
        event::{AccessKind, AccessMode},
    };
    if event.need_rescan() {
        return true;
    }
    // Indexing opens and reads the watched files. Those events cannot change a snapshot.
    if matches!(
        event.kind,
        EventKind::Access(
            AccessKind::Open(_) | AccessKind::Read | AccessKind::Close(AccessMode::Read)
        )
    ) {
        return false;
    }
    event.paths.is_empty()
        || event.paths.iter().any(|path| {
            if metadata.contains(path) {
                return true;
            }
            let Ok(inside) = path.strip_prefix(root) else { return false };
            if inside.starts_with(".git") {
                return false;
            }
            !store::local::is_internal(inside) || replaced(inside, event)
        })
}

/// A directory swap can replace the database without an event for the file itself.
fn replaced(path: &Path, event: &Event) -> bool {
    use notify::{EventKind, event::ModifyKind};
    let local = Path::new(store::local::LOCAL);
    matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
    ) && (path == local || path == local.join(store::Store::FILE))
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
        let rescan = Event::default().set_flag(Flag::Rescan);
        assert!(relevant(root, &[], &rescan));
        assert!(relevant(root, &[], &rescan.add_path(root.join(".git/index"))));
        assert!(relevant(root, &[], &Event::default()));
    }

    #[test]
    fn reading_source_does_not_schedule_another_refresh() {
        use notify::{
            EventKind,
            event::{AccessKind, AccessMode},
        };
        let root = Path::new("repo");
        let access = |kind| Event::new(EventKind::Access(kind)).add_path(root.join("bank.py"));
        let opened = access(AccessKind::Open(AccessMode::Any));
        assert!(!relevant(root, &[], &opened));
        assert!(!relevant(root, &[], &access(AccessKind::Read)));
        assert!(!relevant(root, &[], &access(AccessKind::Close(AccessMode::Read))));
        assert!(relevant(root, &[], &access(AccessKind::Close(AccessMode::Write))));
        assert!(relevant(root, &[], &opened.set_flag(Flag::Rescan)));
    }

    #[test]
    fn runtime_neighbors() {
        let root = Path::new("repo");
        let changed = |file| relevant(root, &[], &Event::default().add_path(root.join(file)));
        assert!(changed(".stopslop/documents/overview.md"));
        assert!(!changed(".stopslop/local/worktrees/id/src/main.rs"));
        assert!(changed("src/stopslop/ui.json"));
        assert!(!changed(".stopslop/local/ui.json"));
        assert!(!changed(".stopslop/local/stopslop.db.apply"));
        assert!(!changed(".stopslop/local/stopslop.db.proposal.53.tmp"));
    }

    #[test]
    fn database_replacement() {
        use notify::{
            EventKind,
            event::{ModifyKind, RenameMode},
        };
        let root = Path::new("repo");
        let renamed = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::To)));
        let modified = Event::new(EventKind::Modify(ModifyKind::Any));
        assert!(relevant(
            root,
            &[],
            &renamed.clone().add_path(root.join(".stopslop/local/stopslop.db"))
        ));
        assert!(!relevant(
            root,
            &[],
            &renamed.add_path(root.join(".stopslop/local/stopslop.db-wal"))
        ));
        assert!(!relevant(root, &[], &modified.add_path(root.join(".stopslop/local/stopslop.db"))));
    }

    #[test]
    fn coalesced_edits() -> Result<()> {
        let root = PathBuf::from("repo");
        let (sender, changes) = sync_channel(1);
        let report = notifications(root.clone(), vec![], sender);
        let ignored = Event::default()
            .add_path(root.join(".git/index"))
            .add_path(root.join(".stopslop/local/stopslop.db-wal"));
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
