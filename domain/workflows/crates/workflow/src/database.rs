mod history;

pub use history::RunSummary;
use history::{read_run, store};

use crate::apply::filesystem;
use crate::catalog::EXPECTED_KIND;
use crate::setup::{APPLY, GOAL, INIT, NAMES, PROPOSAL, SEED, Setup, is_setup};
use crate::{Catalog, Definition, Run, bootstrap, schema};
use ::error::{Error, Kind};
use anyhow::{Context as _, Result, bail, ensure};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use store::{database_error as storage, docs};

/// Resolve from a subdirectory without walking beyond the nearest project.
///
/// # Errors
/// When the requested directory cannot be opened.
pub fn root(directory: &Path) -> Result<PathBuf> {
    let dir = source::Root::resolve(directory)?;
    for ancestor in dir.ancestors() {
        if project_root(ancestor)? {
            return Ok(ancestor.to_owned());
        }
    }
    Ok(dir)
}

fn project_root(path: &Path) -> Result<bool> {
    for marker in [".git", spec::Spec::FILE, arch::DATABASE] {
        if path.join(marker).try_exists().map_err(filesystem)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn existing(directory: &Path, flags: OpenFlags) -> Result<Option<Connection>> {
    if store::local::inspect(&directory.join("stopslop"))?.is_none() {
        return Ok(None);
    }
    let db = Connection::open_with_flags(directory.join(arch::DATABASE), flags).map_err(storage)?;
    db.busy_timeout(Duration::from_secs(15)).map_err(storage)?;
    store::check_database(&db)?;
    Ok(Some(db))
}

fn seeded(db: &Connection) -> Result<bool> {
    Ok(schema::initialized(db)? && docs::seeded(db)?)
}

/// Read setup progress without creating storage or repairing cached summaries.
///
/// # Errors
/// Returns an error if local storage is unsafe, unreadable or corrupt.
pub fn next_setup(directory: &Path) -> Result<Setup> {
    let Some(db) = existing(&root(directory)?, OpenFlags::SQLITE_OPEN_READ_ONLY)? else {
        return Ok(Setup::Init);
    };
    if !seeded(&db)? {
        return Ok(Setup::Seed);
    }
    if let Some(id) = history::pending_setup(&db)? {
        return Ok(Setup::Resume { run: id });
    }
    setup_definitions(&db)
}

fn setup_definitions(db: &Connection) -> Result<Setup> {
    let count: u8 = db
        .query_row(
            "SELECT count(*) FROM workflow_definition WHERE kind='workflow' AND id IN (?1,?2)",
            NAMES,
            |row| row.get(0),
        )
        .map_err(storage)?;
    Ok(if usize::from(count) == NAMES.len() { Setup::Start } else { Setup::Restore })
}

/// The workflow tables in a repository's database.
pub struct Project {
    db: Connection,
    directory: PathBuf,
}

impl Project {
    /// Create local storage only. The first setup workflow owns the spec.
    ///
    /// # Errors
    /// If the root, ignore file or database cannot be prepared.
    pub fn init(directory: &Path) -> Result<PathBuf> {
        let directory = root(directory)?;
        let cache = download::Cache::locate().ok();
        store::init(&directory, cache.as_ref().map(download::Cache::directory))?;
        Ok(directory)
    }

    /// Open an existing catalog without installing defaults.
    ///
    /// # Errors
    /// If the project has not been initialized and seeded.
    pub fn open(directory: &Path) -> Result<Self> {
        let project = Self::connect(directory)?;
        ensure!(seeded(&project.db)?, Error::failed_precondition(SEED));
        Ok(project)
    }

    /// Replace bundled skills and tasks and return newly installed template IDs.
    ///
    /// # Errors
    /// Invalid seeds or inaccessible project storage.
    pub fn seed(directory: &Path) -> Result<Vec<String>> {
        let mut project = Self::connect(directory)?;
        initialize(&mut project.db)
    }

    fn connect(directory: &Path) -> Result<Self> {
        let directory = root(directory)?;
        let db = existing(&directory, OpenFlags::SQLITE_OPEN_READ_WRITE)?
            .context(Error::failed_precondition(INIT))?;
        Ok(Self { db, directory })
    }

    /// Read current definitions independent of frozen runs.
    ///
    /// # Errors
    /// When the catalog cannot be decoded.
    pub fn catalog(&self) -> Result<Catalog> {
        read_catalog(&self.db)
    }

    /// List run progress newest first. Missing summaries are rebuilt from frozen runs.
    ///
    /// # Errors
    /// If the history cannot be read or repaired.
    pub fn runs(&self) -> Result<Vec<RunSummary>> {
        history::list(&self.db)
    }

    /// Create or replace a complete definition for future runs.
    ///
    /// # Errors
    /// Invalid fields, references or storage failure.
    pub fn save(&mut self, item: &Definition) -> Result<()> {
        if let Definition::Task(task) = item {
            task.require_example()?;
        }
        let (kind, id) = item.key();
        edit(&mut self.db, |tx| save_entry(tx, kind, id, item))
    }

    /// Remove an unreferenced catalog definition.
    ///
    /// # Errors
    /// Unknown entry, remaining references or storage failure.
    pub fn delete(&mut self, kind: &str, id: &str) -> Result<()> {
        ensure!(
            matches!(kind, "skill" | "task" | "workflow"),
            Error::invalid_argument(EXPECTED_KIND).field("kind", EXPECTED_KIND)
        );
        edit(&mut self.db, |tx| delete_entry(tx, kind, id))
    }

    /// Freeze the current catalog and start a run.
    ///
    /// # Errors
    /// When the workflow, mode or request is invalid or cannot be persisted.
    pub fn start(&mut self, name: &str, request: String, mode: String) -> Result<Run> {
        let tx =
            self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let catalog = read_catalog(&tx)?;
        catalog.validate()?;
        let mut run = Run::start(&catalog, name, request, mode)?;
        if is_setup(name) {
            run.baseline = crate::apply::existing(&self.directory)?;
        }
        tx.execute("INSERT INTO workflow_run(content) VALUES('')", []).map_err(storage)?;
        run.id = tx.last_insert_rowid();
        store(&tx, &run)?;
        tx.commit().map_err(storage)?;
        Ok(run)
    }

    /// Resume a run, defaulting to the most recently started.
    ///
    /// # Errors
    /// When no matching run exists or a snapshot cannot be read.
    pub fn status(&self, id: Option<i64>) -> Result<Run> {
        let mut run = read_run(&self.db, id)?;
        history::suggest(&self.db, &mut run)?;
        Ok(run)
    }

    /// Apply the frozen proposal after approval.
    ///
    /// # Errors
    /// On missing consent, conflicting edits, invalid policy or unavailable modules.
    pub fn apply(&self, id: i64) -> Result<()> {
        crate::apply::install(&self.directory, &self.status(Some(id))?)
    }

    /// Advance only the current task under a write lock.
    ///
    /// # Errors
    /// On stale positions, invalid outcomes or attempts to bypass approval.
    pub fn mark(
        &mut self,
        (run, position): (i64, usize),
        update: crate::Update<'_>,
        note: String,
    ) -> Result<Run> {
        let tx =
            self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let mut run = read_run(&tx, Some(run))?;
        run.mark(position, update, note, |run, note| verify_setup(&self.directory, run, note))?;
        if run.mode == "full" && run.current().is_none() {
            verify_docs(&tx, &self.directory)?;
        }
        store(&tx, &run)?;
        history::suggest(&tx, &mut run)?;
        tx.commit().map_err(storage)?;
        Ok(run)
    }
}

fn verify_setup(directory: &Path, run: &Run, note: &str) -> Result<()> {
    match run.current().map(|i| i.task.id.as_str()) {
        Some(PROPOSAL) => verify_proposal(note)?,
        Some(GOAL) => verify_goal(directory)?,
        Some(APPLY) => crate::apply::verify(directory, run)?,
        _ => {}
    }
    Ok(())
}

fn verify_proposal(note: &str) -> Result<()> {
    let invalid = |message: &str| Error::invalid_argument(message).at("note");
    note.parse::<spec::Spec>()
        .with_context(|| invalid("invalid spec proposal"))?
        .finished()
        .with_context(|| invalid("incomplete spec proposal"))?;
    Ok(())
}

fn verify_goal(directory: &Path) -> Result<()> {
    let goal = docs::Markdown::read(directory, "goal").map_err(goal_error)?;
    ensure!(
        !goal.summary.stale,
        Error::failed_precondition("review the stale project goal in Docs")
            .with_reason("stale_document")
            .with("id", "goal")
    );
    Ok(())
}

fn goal_error(error: anyhow::Error) -> anyhow::Error {
    if error.downcast_ref::<Error>().is_some_and(|f| f.kind == Kind::NotFound) {
        error.context(Error::failed_precondition(
            "save the approved project goal with docs_save before marking done",
        ))
    } else {
        error
    }
}

fn verify_docs(db: &Connection, directory: &Path) -> Result<()> {
    if let Some(doc) = docs::stale_in(db, directory)?.into_iter().next() {
        let why = doc.template_violation.map_or_else(
            || format!("is stale after changes to {}.", doc.changed.join(", ")),
            |violation| format!("fails its template. {violation}"),
        );
        let message = format!(
            "Document '{}' {why} Review docs_read(stale=true) and update stale documents with docs_save before completing this run.",
            doc.id
        );
        bail!(Error::failed_precondition(message).with_reason("stale_document").with("id", doc.id));
    }
    Ok(())
}

fn initialize(db: &mut Connection) -> Result<Vec<String>> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    schema::install(&tx)?;
    seed(&tx, bootstrap::Bootstrap::seed()?)?;
    read_catalog(&tx)?.validate()?;
    let added = docs::seed_in(&tx)?;
    tx.commit().map_err(storage)?;
    Ok(added)
}

fn edit(db: &mut Connection, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    change(&tx)?;
    // A dangling reference rolls back the entire write.
    read_catalog(&tx)?.validate()?;
    tx.commit().map_err(storage)
}

fn save_entry(db: &Connection, kind: &str, id: &str, item: &impl serde::Serialize) -> Result<()> {
    db.execute(
        "INSERT INTO workflow_definition(kind,id,content) VALUES(?1,?2,?3)
        ON CONFLICT(kind,id) DO UPDATE SET content=excluded.content",
        [kind, id, &serde_json::to_string(item)?],
    )
    .map_err(storage)?;
    Ok(())
}

fn delete_entry(db: &Connection, kind: &str, id: &str) -> Result<()> {
    let count = db
        .execute("DELETE FROM workflow_definition WHERE kind=?1 AND id=?2", [kind, id])
        .map_err(storage)?;
    ensure!(count == 1, Error::not_found(format!("no {kind} named {id}")));
    Ok(())
}

fn read_catalog(db: &Connection) -> Result<Catalog> {
    let mut catalog = Catalog::default();
    let mut query = db
        .prepare("SELECT kind,content FROM workflow_definition ORDER BY kind,id")
        .map_err(storage)?;
    let mut rows = query.query([]).map_err(storage)?;
    while let Some(row) = rows.next().map_err(storage)? {
        load_entry(&mut catalog, row)?;
    }
    Ok(catalog)
}

fn load_entry(catalog: &mut Catalog, row: &rusqlite::Row<'_>) -> Result<()> {
    let data: String = row.get(1).map_err(storage)?;
    match row.get::<_, String>(0).map_err(storage)?.as_str() {
        "skill" => catalog.skills.push(serde_json::from_str(&data)?),
        "task" => catalog.tasks.push(serde_json::from_str(&data)?),
        "workflow" => catalog.workflows.push(serde_json::from_str(&data)?),
        _ => bail!(Error::internal("invalid stored catalog entry")),
    }
    Ok(())
}

fn seed(tx: &Connection, catalog: Catalog) -> Result<()> {
    for s in catalog.skills {
        save_entry(tx, "skill", &s.id, &s)?;
    }
    for t in catalog.tasks {
        save_entry(tx, "task", &t.id, &t)?;
    }
    for workflow in catalog.workflows {
        seed_workflow(tx, &workflow)?;
    }
    Ok(())
}

fn seed_workflow(tx: &Connection, workflow: &crate::Workflow) -> Result<()> {
    tx.execute(
        "INSERT INTO workflow_definition(kind,id,content) VALUES('workflow',?1,?2)
             ON CONFLICT(kind,id) DO NOTHING",
        [&workflow.id, &serde_json::to_string(workflow)?],
    )
    .map_err(storage)?;
    Ok(())
}

#[cfg(test)]
mod tests;
