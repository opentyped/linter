//! Record completed project operations. Only registered names, typed outcomes and run numbers
//! cross this boundary. A busy or read-only log must never change a command's result.
use error::Result;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        mpsc::{self, Receiver, SyncSender},
    },
    time::{Duration, Instant, SystemTime},
};
use store::logs::{self, Entry};

/// Which client initiated the operation.
#[derive(Clone, Copy)]
pub enum Origin {
    /// A terminal command, including the editor extension.
    Cli,
    /// An agent tool invocation.
    Mcp,
    /// A user action in the local web UI.
    Ui,
}

impl Origin {
    const fn label(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Mcp => "mcp",
            Self::Ui => "ui",
        }
    }
}

/// Optional links to the run and checklist position being acted on.
#[derive(Clone, Copy, Default)]
pub struct Target {
    /// Run number.
    pub run: Option<i64>,
    /// One-based checklist position.
    pub position: Option<i64>,
}

impl Target {
    /// Take only numeric run coordinates from a structured command or reply.
    pub fn link(&mut self, value: &serde_json::Value) {
        self.run = value
            .get("run")
            .or_else(|| value.get(store::WORKFLOW_ID))
            .and_then(serde_json::Value::as_i64)
            .or(self.run);
        self.position = value.get("position").and_then(serde_json::Value::as_i64).or(self.position);
    }
}

/// One bounded writer for all projects served by this process.
pub struct Journal {
    origin: Origin,
    writer: OnceLock<Option<SyncSender<Message>>>,
}

impl Journal {
    /// Open lazily so schema discovery requires no thread or database.
    #[must_use]
    pub const fn new(origin: Origin) -> Self {
        Self { origin, writer: OnceLock::new() }
    }

    /// Time one operation. Use a known name, never a request path or user input.
    ///
    /// # Errors
    /// Exactly the operation's own failure.
    pub fn record<T>(
        &self,
        directory: &Path,
        name: &str,
        action: impl FnOnce(&mut Target) -> Result<T>,
    ) -> Result<T> {
        let start = Instant::now();
        let mut link = Target::default();
        let result = action(&mut link);
        // Setup guidance must leave an unfinished project unchanged.
        // A failed upgrade may have stopped at an unrelated destination database.
        if result.as_ref().is_err_and(|e| {
            e.reason.as_deref() == Some(command::MISSING_SPEC)
                || (matches!(self.origin, Origin::Cli) && name == "upgrade")
        }) {
            return result;
        }
        let entry = Entry {
            id: 0,
            timestamp_ms: millis(SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default()),
            duration_ms: millis(start.elapsed()),
            origin: self.origin.label().into(),
            operation: name.into(),
            workflow_id: link.run.filter(|n| *n > 0),
            position: link.position.filter(|n| *n > 0),
            error_kind: result.as_ref().err().map(|e| e.kind.as_str().into()),
        };
        self.send(directory, entry);
        result
    }

    fn send(&self, directory: &Path, entry: Entry) {
        if !matches!(self.origin, Origin::Cli)
            && let Some(sender) = self.writer.get_or_init(background)
        {
            drop(sender.try_send((directory.to_owned(), entry)));
        } else {
            persist(directory, &[entry]);
        }
    }
}

fn millis(time: Duration) -> i64 {
    i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
}

type Message = (PathBuf, Entry);

// Both servers own a Tokio runtime. Shutdown drains this worker when the last sender drops.
fn background() -> Option<SyncSender<Message>> {
    let runtime = tokio::runtime::Handle::try_current().ok()?;
    let (sender, receiver) = mpsc::sync_channel(1024);
    drop(runtime.spawn_blocking(move || consume(&receiver)));
    Some(sender)
}

fn consume(queue: &Receiver<Message>) {
    while let Ok(first) = queue.recv() {
        let mut groups = BTreeMap::<PathBuf, Vec<Entry>>::new();
        for (directory, entry) in std::iter::once(first).chain(queue.try_iter().take(127)) {
            groups.entry(directory).or_default().push(entry);
        }
        for (directory, entries) in groups {
            persist(&directory, &entries);
        }
    }
}

fn persist(directory: &Path, entries: &[Entry]) {
    if let Ok(root) = workflow::root(directory) {
        drop(logs::append(&root, entries));
    }
}
