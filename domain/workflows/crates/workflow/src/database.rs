//! Open the nearest project. Only execution state lives in `SQLite`.
pub(crate) mod assignments;
pub(crate) mod history;
pub(crate) mod lifecycle;
pub(crate) mod outputs;
mod stages;
pub(crate) mod submission;

use crate::{Run, RunSummary, StagePreview, run::Frozen};
use crate::{Setup, builtin::NAMES, setup::INIT};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use rusqlite::{Connection, OptionalExtension as _, params};
use snapshots::Repository;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};
use store::resources::random_id;
use store::{ProjectAccess, database_error, local, open_existing_project};

pub(crate) const LOCK: &str = "workflow.lock";
const TIMEOUT: Duration = Duration::from_secs(15);

/// Resolve from a subdirectory without crossing a Git boundary.
///
/// # Errors
/// A directory or marker cannot be inspected.
pub fn root(directory: &Path) -> Result<PathBuf> {
    let dir = source::Root::resolve(directory)?;
    for ancestor in dir.ancestors() {
        if has_marker(ancestor, local::PROJECT)? || has_marker(ancestor, ".git")? {
            return Ok(ancestor.to_owned());
        }
    }
    Ok(dir)
}

fn has_marker(directory: &Path, marker: &str) -> Result<bool> {
    match directory.join(marker).symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(source::read_error(e, marker)),
    }
}

/// Infer write authority only for a resolved project root in the managed worktree layout.
///
/// # Errors
/// A managed checkout has no live, writable assignment in its registered owner.
pub fn writer_run(root: &Path) -> Result<Option<i64>> {
    let Some((owner, id)) = crate::paths::assignment(root) else { return Ok(None) };
    let db = open_existing_project(owner, ProjectAccess::ReadOnly, TIMEOUT)?
        .context(Error::permission_denied("missing assignment owner database"))?;
    let project = Project { db, root: owner.to_owned() };
    let (checkout, run) = project.working_directory(id, true)?;
    ensure!(
        checkout.canonicalize()? == root,
        Error::permission_denied("assignment checkout does not match the project root")
    );
    Ok(Some(run))
}

/// Determine how to set up a checkout without creating local state.
///
/// # Errors
/// The project directory or runtime database is invalid.
pub fn next_setup(directory: &Path) -> Result<Setup> {
    let root = root(directory)?;
    if !root.join(local::PROJECT).try_exists()? {
        return Ok(Setup::Init);
    }
    match pending_setup(&root)? {
        Some(id) => Ok(Setup::Resume { run: id.parse()? }),
        None => Ok(Setup::Start),
    }
}

fn pending_setup(root: &Path) -> Result<Option<String>> {
    let query = "SELECT id FROM workflow_run
                 WHERE workflow IN (?1,?2) AND status IN ('active','review')
                 ORDER BY started_at DESC, rowid DESC LIMIT 1";
    match open_existing_project(root, ProjectAccess::ReadOnly, TIMEOUT)? {
        Some(db) if db.table_exists(None, store::RUN_TABLE)? => {
            db.query_row(query, NAMES, |row| row.get(0)).optional().map_err(database_error)
        }
        _ => Ok(None),
    }
}

/// A checkout and the local execution database for its workflow runs.
pub struct Project {
    pub(crate) db: Connection,
    pub(crate) root: PathBuf,
}

impl Project {
    /// Initialize private storage. Bundled definitions are available immediately.
    ///
    /// # Errors
    /// The project, index or ignore rules cannot be prepared.
    pub fn init(directory: &Path) -> Result<PathBuf> {
        let directory = root(directory)?;
        let cache = download::Cache::locate().ok();
        store::init(&directory, cache.as_ref().map(download::Cache::directory))?;
        Ok(directory)
    }

    /// Open a project, recreating the disposable database in a fresh checkout.
    ///
    /// # Errors
    /// The project is absent or local storage cannot be opened.
    pub fn open(directory: &Path) -> Result<Self> {
        let root = root(directory)?;
        ensure!(root.join(local::PROJECT).is_dir(), Error::failed_precondition(INIT));
        let open = || open_existing_project(&root, ProjectAccess::ReadWrite, TIMEOUT);
        let db = match open()? {
            Some(db) if db.table_exists(None, store::RUN_TABLE)? => db,
            _ => {
                Self::init(&root)?;
                open()?.context(Error::failed_precondition(INIT))?
            }
        };
        Ok(Self { db, root })
    }

    /// Editable definitions for this checkout.
    #[must_use]
    pub fn library(&self) -> crate::Library<'_> {
        crate::Library { root: &self.root }
    }

    /// The project root, irrespective of the command's working directory.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.root
    }

    /// Resolve a live, claimed checkout and its run from the same assignment snapshot.
    ///
    /// # Errors
    /// Missing or unauthorized checkout, or an attempted write by a reviewer.
    pub fn working_directory(&self, assignment: &str, write: bool) -> Result<(PathBuf, i64)> {
        let (run, frozen) = self.locate(assignment)?;
        let stage = run.current()?;
        let item = stage.assignment(assignment)?;
        ensure!(
            run.header.status == "active" && matches!(item.status.as_str(), "active" | "conflict"),
            Error::failed_precondition("claim the assignment before using its checkout")
        );
        if write {
            let can_write = if item.coordinator() {
                item.writable(stage, &frozen)?
            } else {
                crate::Task::find(&frozen.catalog.tasks, &item.pending()?.task)?.writes()
            };
            ensure!(can_write, Error::permission_denied("read-only assignment"));
        }
        let path = item
            .worktree
            .as_deref()
            .context(Error::permission_denied("assignment has no project checkout"))?;
        let path = Path::new(path);
        self.git()?.worktree(path).check_owner()?;
        Ok((path.to_owned(), run.header.id))
    }
}

pub(crate) fn now() -> Result<i64> {
    Ok(i64::try_from(
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis(),
    )?)
}

pub(crate) fn create_stage(
    db: &Connection,
    id: i64,
    position: usize,
    base: &str,
    frozen: &Frozen,
) -> Result<()> {
    let stage = frozen.flow()?.stages.get(position - 1).context("missing scheduled stage")?;
    db.execute("INSERT INTO workflow_stage(run_id,position,name,baseline,status) VALUES (?1,?2,?3,?4,'active')",
        params![id.to_string(),i64::try_from(position)?,stage.name,base])?;
    let key = db.last_insert_rowid();
    for group in &stage.groups {
        db.execute(
            "INSERT INTO workflow_assignment(id,stage_id,name,role,status)
                    VALUES (?1,?2,?3,'group','ready')",
            params![random_id()?.to_string(), key, group.name],
        )?;
    }
    if frozen.review.required(stage) {
        db.execute(
            "INSERT INTO workflow_assignment(id,stage_id,name,role,status)
                    VALUES (?1,?2,?3,'coordinator','waiting')",
            params![random_id()?.to_string(), key, crate::stage::COORDINATOR],
        )?;
    }
    Ok(())
}

impl Project {
    pub(crate) fn git(&self) -> Result<Repository> {
        let git = Repository::open(&self.root).context(Error::failed_precondition(
            "workflow execution requires a Git checkout. Initialize Git in the project root first",
        ))?;
        ensure!(
            git.root() == self.root,
            Error::failed_precondition("start workflows at the Git checkout root")
        );
        Ok(git)
    }

    /// Keep a workflow's original instructions available for inspection.
    ///
    /// # Errors
    /// Unknown run or stage.
    pub fn preview_run(&self, run: i64, stage: &str) -> Result<StagePreview> {
        let (_, frozen) = history::load(&self.db, &self.root, Some(run))?;
        let mut preview = StagePreview::frozen(
            &frozen.catalog,
            frozen.flow()?,
            stage,
            &frozen.mode,
            frozen.review,
        )?;
        InstructionHistory(self).restore(run, stage, &mut preview)?;
        Ok(preview)
    }
}

impl Project {
    pub(crate) fn lock(&self) -> Result<std::fs::File> {
        store::resources::lock(&self.root, LOCK)
    }
    /// Runs in reverse creation order.
    ///
    /// # Errors
    /// The local history cannot be queried.
    pub fn runs(&self) -> Result<Vec<RunSummary>> {
        history::list(&self.db)
    }
    /// Read a specific run, or the most recent one.
    ///
    /// # Errors
    /// The run is missing or its definition is invalid.
    pub fn status(&self, id: Option<i64>) -> Result<Run> {
        Ok(history::load(&self.db, &self.root, id)?.0)
    }
    pub(crate) fn locate(&self, assignment: &str) -> Result<(Run, Frozen)> {
        let run = history::owner(&self.db, assignment)?;
        history::load(&self.db, &self.root, Some(run))
    }
}

impl Project {
    /// Inspect a ready or active assignment without allocating a worktree.
    ///
    /// # Errors
    /// The assignment is unknown, completed or still waiting for other groups.
    pub fn brief(&self, id: &str) -> Result<crate::Brief> {
        let (run, frozen) = self.locate(id)?;
        let (_, item) = run.active_assignment(id)?;

        let conflicts = if item.status == "conflict" {
            self.git()?.worktree(&crate::paths::checkout(&self.root, &item.id)?).conflicts()?
        } else {
            Vec::new()
        };

        crate::Brief::build(&self.root, &run, &frozen, item, conflicts)
    }
}

const INSTRUCTIONS: &str = "workflow_instruction";

/// Exact agent instructions retained with each task occurrence.
pub struct InstructionHistory<'a>(pub &'a Project);

impl InstructionHistory<'_> {
    /// Save only the scoped Markdown a claimed task receives. A new claim can
    /// update conflict instructions. Ordinary reads never replace a claim.
    ///
    /// # Errors
    /// The local run database cannot retain the instructions.
    pub fn record(&self, id: &str, position: u64, markdown: &str, claimed: bool) -> Result<()> {
        // Existing checkouts predate the optional history table.
        if !self.0.db.table_exists(None, INSTRUCTIONS)? {
            self.0.db.execute_batch(store::Schema::Workflows.sql()?)?;
        }
        self.0.db.execute(
            "INSERT INTO workflow_instruction(assignment_id, position, markdown)
             SELECT id, ?2, ?3 FROM workflow_assignment
             WHERE id=?1 AND status IN ('active', 'conflict') AND agent IS NOT NULL
             ON CONFLICT(assignment_id,position) DO UPDATE SET markdown=excluded.markdown
             WHERE ?4 AND markdown != excluded.markdown",
            params![id, i64::try_from(position)?, markdown, claimed],
        )?;
        Ok(())
    }

    fn restore(&self, run: i64, stage: &str, preview: &mut StagePreview) -> Result<()> {
        if !self.0.db.table_exists(None, INSTRUCTIONS)? {
            return Ok(());
        }
        let mut messages = self.messages(run, stage)?;
        for task in &mut preview.assignments {
            task.markdown = messages.remove(&(task.group.clone(), task.position));
        }
        Ok(())
    }

    fn messages(&self, run: i64, stage: &str) -> Result<BTreeMap<(String, usize), String>> {
        let mut query = self.0.db.prepare(
            "SELECT a.name, i.position, i.markdown FROM workflow_stage s
             JOIN workflow_assignment a ON a.stage_id = s.id
             JOIN workflow_instruction i ON i.assignment_id = a.id
             WHERE s.run_id = ?1 AND s.name = ?2",
        )?;
        let mut rows = query.query(params![run.to_string(), stage])?;
        let mut messages = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let position = usize::try_from(row.get::<_, i64>(1)?)?;
            messages.insert((row.get(0)?, position), row.get(2)?);
        }
        Ok(messages)
    }
}
