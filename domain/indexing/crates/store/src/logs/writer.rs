//! A single process writer. Slow or broken projects cannot stall a producer.
use super::{
    capture::{DbLayer, Sender},
    entry::{Entry, append},
};
use anyhow::Result;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    time::Duration,
};
use tracing_subscriber::layer::SubscriberExt as _;

const QUEUED: usize = 1024;
const BATCH: usize = 128;

type Resolve = fn(&Path) -> Result<PathBuf>;

/// Keep this alive until the process has finished emitting events. The global layer
/// only holds a weak reference, so dropping the guard closes the worker's queue.
#[must_use]
pub struct Guard {
    sender: Option<Arc<Sender>>,
    finished: Receiver<()>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        drop(self.sender.take());
        // Give short-lived CLI writes time to commit, even outside a Tokio runtime.
        // Never wait indefinitely for a locked project or a slow filesystem.
        let _finished = self.finished.recv_timeout(Duration::from_millis(300));
    }
}

/// Install the process subscriber. Resolve each operation's directory on the
/// worker so a single MCP server can safely handle unrelated projects.
/// Thread startup or subscriber conflicts simply disable persistence.
pub fn init(resolve: Resolve) -> Guard {
    let (sender, queue) = mpsc::sync_channel(QUEUED);
    let sender = Arc::new(sender);
    let (done, finished) = mpsc::channel();
    let layer = DbLayer(Arc::downgrade(&sender));
    if tracing::subscriber::set_global_default(tracing_subscriber::registry().with(layer)).is_ok() {
        // stopslop:allow deny -- the queue blocks for the process lifetime and would monopolize a Rayon worker
        let worker = std::thread::Builder::new().name("project-logs".into());
        let _worker = worker.spawn(move || {
            consume(&queue, resolve);
            let _sent = done.send(());
        });
    }
    Guard { sender: Some(sender), finished }
}

fn consume(queue: &Receiver<(PathBuf, Entry)>, resolve: Resolve) {
    while let Ok(first) = queue.recv() {
        // Resolve a directory only once per batch. Group by root in receive order
        // so commands from different subdirectories still share a stable cursor.
        let mut roots = BTreeMap::new();
        let mut groups = BTreeMap::<PathBuf, Vec<Entry>>::new();
        for (directory, entry) in std::iter::once(first).chain(queue.try_iter().take(BATCH - 1)) {
            let resolved = roots.entry(directory).or_insert_with_key(|dir| resolve(dir));
            if let Ok(root) = resolved {
                groups.entry(root.clone()).or_default().push(entry);
            }
        }
        for (root, entries) in groups {
            drop(append(&root, &entries));
        }
    }
}
