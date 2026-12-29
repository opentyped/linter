mod entries;
pub mod goal;
mod history;
use entries::{delete_entry, edit, read_catalog, save_entry, seed};

pub use history::RunSummary;
use history::{read_run, store};

use crate::apply::filesystem;
use crate::catalog::EXPECTED_KIND;
use crate::setup::{APPLY, GOAL, INIT, NAMES, PROPOSAL, REPORT, SEED, Setup, is_setup};
use crate::{Catalog, Definition, Run, bootstrap, design, discovery, revision, schema};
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
    setup_state(&db)
}

fn setup_state(db: &Connection) -> Result<Setup> {
    if !seeded(db)? {
        return Ok(Setup::Seed);
    }
    match history::pending_setup(db)? {
        Some(id) => Ok(Setup::Resume { run: id }),
        None => setup_definitions(db),
    }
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

fn connect(directory: &Path) -> Result<Connection> {
    existing(directory, OpenFlags::SQLITE_OPEN_READ_WRITE)?
        .context(Error::failed_precondition(INIT))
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
        let directory = root(directory)?;
        let db = connect(&directory)?;
        ensure!(seeded(&db)?, Error::failed_precondition(SEED));
        Ok(Self { db, directory })
    }

    /// Refresh bundled skills, tasks and untouched workflows. Return newly installed template IDs.
    ///
    /// # Errors
    /// Invalid seeds or inaccessible project storage.
    pub fn seed(directory: &Path) -> Result<Vec<String>> {
        initialize(&mut connect(&root(directory)?)?)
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
        match item {
            Definition::Task(task) => task.require_evidence()?,
            Definition::Workflow(flow) => flow.validate_design()?,
            Definition::Skill(_) => {}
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
        ensure!(
            kind != "task" || id != design::CONSOLIDATE,
            Error::failed_precondition("every stage requires evaluate/consolidation")
        );
        edit(&mut self.db, |tx| delete_entry(tx, kind, id))
    }

    /// Freeze the current catalog and start a run.
    ///
    /// # Errors
    /// When the workflow, mode or request is invalid or cannot be persisted.
    pub fn start(&mut self, name: &str, request: String, mode: String) -> Result<Run> {
        self.start_after(name, request, Some(mode), None)
    }

    /// Start from revised requirements, retaining earlier evidence in its original checklist.
    ///
    /// # Errors
    /// As for [`Self::start`]. An earlier run must be blocked or complete and use the same workflow.
    pub fn start_after(
        &mut self,
        name: &str,
        request: String,
        mode: Option<String>,
        previous_run: Option<i64>,
    ) -> Result<Run> {
        let tx =
            self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let catalog = read_catalog(&tx)?;
        catalog.validate()?;
        let prior = previous_run.map(|id| read_run(&tx, Some(id))).transpose()?;
        let mode = match &prior {
            Some(earlier) => revision::mode(earlier, name, mode.as_deref())?,
            None => mode.unwrap_or_else(|| "full".into()),
        };
        let mut run = Run::start(&catalog, name, request, mode)?;
        if is_setup(name) {
            run.baseline = crate::apply::existing(&self.directory)?;
        }
        history::insert(&tx, &mut run, prior)?;
        tx.commit().map_err(storage)?;
        Ok(run.handoff())
    }

    /// Resume a run, defaulting to the most recently started.
    ///
    /// # Errors
    /// When no matching run exists or a snapshot cannot be read.
    pub fn status(&self, id: Option<i64>) -> Result<Run> {
        let mut run = read_run(&self.db, id)?;
        history::suggest(&self.db, &mut run)?;
        Ok(run.handoff())
    }

    /// Apply the frozen proposal after approval.
    ///
    /// # Errors
    /// On missing consent, conflicting edits, invalid policy or unavailable modules.
    pub fn apply(&self, id: i64) -> Result<()> {
        crate::apply::install(&self.directory, &self.status(Some(id))?)
    }

    /// Record a ready task and its document in one write transaction.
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
        run.mark(position, update, note, |run, note| {
            verify_assignment(&self.directory, run, note)
        })?;
        if let Some(record) = discovery_record(&run, position)? {
            let root = &self.directory;
            let digest = discovery::verify(root, record, run.id, run.mode == "plan", |ids| {
                store::annotations::for_workflow(&tx, root, run.id, ids)
            })?;
            ensure!(
                run.baseline.as_ref().is_none_or(|saved| *saved == digest),
                Error::failed_precondition("discovery inventory or evidence changed since review")
            );
            run.baseline = Some(digest);
        }
        if run.mode == "full" && crate::stage::finishing(run.current(), run.items.len()) {
            if run.name == design::SCOPE && run.links.document_id.is_some() {
                verify_goal(&self.directory, &run)?;
            }
            verify_docs(&tx, &self.directory)?;
        }
        store(&tx, &run)?;
        history::suggest(&tx, &mut run)?;
        tx.commit().map_err(storage)?;
        Ok(run.handoff())
    }
}

// Verify at submission and again when the last stage closes, under the same lock as progress.
fn discovery_record(run: &Run, position: usize) -> Result<Option<&str>> {
    let item = &run.items[position - 1];
    if run.name != design::DISCOVERY || run.links.document_id.is_none() || item.status != "done" {
        return Ok(None);
    }
    let task = item.task.id.as_str();
    if !matches!(task, design::ANNOTATIONS | REPORT) && run.current().is_some() {
        return Ok(None);
    }
    let record = match run.mode.as_str() {
        "full" => design::ANNOTATIONS,
        "plan" => REPORT,
        _ => return Ok(None),
    };
    if task == REPORT && record == design::ANNOTATIONS {
        discovery::report(&item.note)?;
    }
    let evidence = run
        .items
        .iter()
        .find(|i| i.task.id == record && i.status == "done")
        .context(Error::failed_precondition("missing discovery evidence"))?;
    Ok(Some(&evidence.note))
}

fn verify_assignment(directory: &Path, run: &Run, note: &str) -> Result<()> {
    match run.current().map(|i| i.task.id.as_str()) {
        Some(PROPOSAL) => verify_proposal(note)?,
        Some(design::GOAL_DRAFT) if run.links.document_id.is_some() => {
            docs::check_goal(directory, note).context(
                Error::invalid_argument(
                    "give the full proposed Goal following the current template",
                )
                .at("note"),
            )?;
        }
        Some(GOAL | design::INSTRUCTIONS) => verify_goal(directory, run)?,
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

fn verify_goal(directory: &Path, run: &Run) -> Result<()> {
    let goal = docs::Markdown::read(directory, "goal").map_err(goal_error)?;
    ensure!(
        !goal.summary.stale,
        Error::failed_precondition("review the stale project goal in Docs")
            .with_reason(docs::STALE_DOCUMENT)
            .with("id", "goal")
    );
    if run.links.document_id.is_some() {
        let proposal = run
            .items
            .iter()
            .rfind(|item| item.task.id == design::GOAL_DRAFT && item.status == "done");
        ensure!(
            proposal.is_some_and(|p| p.note.trim() == goal.body.trim()),
            Error::failed_precondition(
                "the saved Goal must match the final goal proposal approved for this run"
            )
            .with("id", "goal")
        );
    }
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
        bail!(
            Error::failed_precondition(message)
                .with_reason(docs::STALE_DOCUMENT)
                .with("id", doc.id)
        );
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

#[cfg(test)]
mod tests;
