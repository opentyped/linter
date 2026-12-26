use crate::setup::{APPLY, GOAL, PROPOSAL, is_setup};
use crate::{Catalog, Run, bootstrap};
use anyhow::{Context as _, Result, bail, ensure};
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, TransactionBehavior};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use store::docs;

/// Resolve from a subdirectory without walking beyond the nearest project.
///
/// # Errors
/// When the requested directory cannot be opened.
pub fn root(directory: &Path) -> Result<PathBuf> {
    let dir = directory.canonicalize()?;
    ensure!(dir.is_dir(), "expected a project directory");
    Ok(dir
        .ancestors()
        .find(|p| {
            p.join(".git").exists()
                || p.join(spec::Spec::FILE).exists()
                || p.join(arch::DATABASE).exists()
        })
        .unwrap_or(&dir)
        .to_owned())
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
        store::init(&directory)?;
        Ok(directory)
    }

    /// Open an existing catalog without installing defaults.
    ///
    /// # Errors
    /// If the project has not been initialized and seeded.
    pub fn open(directory: &Path) -> Result<Self> {
        let project = Self::connect(directory)?;
        ensure!(
            initialized(&project.db)? && docs::seeded(&project.db)?,
            "missing project defaults. Run `linter seed`"
        );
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
        let path = directory.join(arch::DATABASE);
        ensure!(
            !directory.join("arch").is_symlink() && !path.is_symlink() && path.is_file(),
            "missing local project database. Run `linter init`"
        );
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        db.busy_timeout(Duration::from_secs(15))?;
        Ok(Self { db, directory })
    }

    /// Read current definitions independent of frozen runs.
    ///
    /// # Errors
    /// When the catalog cannot be decoded.
    pub fn catalog(&self) -> Result<Catalog> {
        read_catalog(&self.db)
    }

    /// Return the UI's editable catalog and run history.
    ///
    /// # Errors
    /// When stored definitions or runs cannot be read.
    pub fn overview(&self) -> Result<Value> {
        let tx = self.db.unchecked_transaction()?;
        let mut data = serde_json::to_value(read_catalog(&tx)?)?;
        let rows = tx
            .prepare("SELECT content FROM workflow_run ORDER BY id DESC")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let runs =
            rows.iter().map(|s| serde_json::from_str::<Value>(s)).collect::<Result<Vec<_>, _>>()?;
        data["runs"] = json!(runs);
        tx.commit()?;
        Ok(data)
    }

    /// Save one complete definition, or remove it if no other definition references it.
    ///
    /// # Errors
    /// If IDs, fields or references are invalid, or the write fails.
    pub fn edit(&mut self, kind: &str, id: &str, item: Option<Value>) -> Result<Value> {
        ensure!(matches!(kind, "skill" | "task" | "workflow"), "expected skill, task or workflow");
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match &item {
            Some(value) => save_entry(&tx, kind, id, value)?,
            None => delete_entry(&tx, kind, id)?,
        }
        // Validate inside the transaction so a dangling reference rolls back the write.
        read_catalog(&tx)?.validate()?;
        tx.commit()?;
        Ok(item.unwrap_or_else(|| json!({})))
    }

    /// Freeze the current catalog and start a run.
    ///
    /// # Errors
    /// When the workflow, mode or request is invalid or cannot be persisted.
    pub fn start(&mut self, name: &str, request: String, mode: String) -> Result<Run> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let catalog = read_catalog(&tx)?;
        catalog.validate()?;
        let mut run = Run::start(&catalog, name, request, mode)?;
        if is_setup(name) {
            run.baseline = crate::apply::existing(&self.directory)?;
        }
        tx.execute("INSERT INTO workflow_run(content) VALUES('')", [])?;
        run.id = tx.last_insert_rowid();
        store(&tx, &run)?;
        tx.commit()?;
        Ok(run)
    }

    /// Resume a run, defaulting to the most recently started.
    ///
    /// # Errors
    /// When no matching run exists or a snapshot cannot be read.
    pub fn status(&self, id: Option<i64>) -> Result<Run> {
        read_run(&self.db, id)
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
        status: &str,
        note: String,
        human: bool,
    ) -> Result<Run> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut run = read_run(&tx, Some(run))?;
        if is_setup(&run.name) && status == "done" {
            verify_setup(&self.directory, &run, &note)?;
        }
        run.mark(position, status, note, human)?;
        if run.mode == "full" && run.current().is_none() {
            verify_docs(&tx, &self.directory)?;
        }
        store(&tx, &run)?;
        tx.commit()?;
        Ok(run)
    }
}

fn verify_setup(directory: &Path, run: &Run, note: &str) -> Result<()> {
    match run.current().map(|i| i.task.id.as_str()) {
        Some(PROPOSAL) => {
            note.parse::<spec::Spec>()?.finished()?;
        }
        Some(GOAL) => {
            let goal = docs::read(directory, Some("goal"), None, None, None)
                .context("save the approved project goal with docs_save before marking done")?;
            ensure!(goal["stale"] == false, "review the stale project goal in Docs");
        }
        Some(APPLY) => crate::apply::verify(directory, run)?,
        _ => {}
    }
    Ok(())
}

fn verify_docs(db: &Connection, directory: &Path) -> Result<()> {
    if let Some(doc) = docs::stale_in(db, directory)?.first() {
        bail!(
            "Document '{}' is stale after changes to {}. Review docs_read(stale=true) and update stale documents with docs_save before completing this run.",
            doc.id,
            doc.changed.join(", ")
        );
    }
    Ok(())
}

fn initialized(db: &Connection) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='workflow_definition')",[],|row|row.get(0))?)
}

fn initialize(db: &mut Connection) -> Result<Vec<String>> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !initialized(&tx)? {
        tx.execute_batch(include_str!("schema.sql"))?;
    }
    seed(&tx, bootstrap::Bootstrap::seed()?)?;
    read_catalog(&tx)?.validate()?;
    let added = docs::seed_in(&tx)?;
    tx.commit()?;
    Ok(added)
}

fn save_entry(db: &Connection, kind: &str, id: &str, item: &impl serde::Serialize) -> Result<()> {
    db.execute(
        "INSERT INTO workflow_definition(kind,id,content) VALUES(?1,?2,?3)
        ON CONFLICT(kind,id) DO UPDATE SET content=excluded.content",
        [kind, id, &serde_json::to_string(item)?],
    )?;
    Ok(())
}

fn delete_entry(db: &Connection, kind: &str, id: &str) -> Result<()> {
    let count =
        db.execute("DELETE FROM workflow_definition WHERE kind=?1 AND id=?2", [kind, id])?;
    ensure!(count == 1, "no {kind} named {id}");
    Ok(())
}

fn read_catalog(db: &Connection) -> Result<Catalog> {
    let mut catalog = Catalog::default();
    let mut query = db.prepare("SELECT kind,content FROM workflow_definition ORDER BY kind,id")?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let data: String = row.get(1)?;
        match row.get::<_, String>(0)?.as_str() {
            "skill" => catalog.skills.push(serde_json::from_str(&data)?),
            "task" => catalog.tasks.push(serde_json::from_str(&data)?),
            "workflow" => catalog.workflows.push(serde_json::from_str(&data)?),
            other => bail!("unknown catalog entry {other}"),
        }
    }
    Ok(catalog)
}

fn read_run(db: &Connection, id: Option<i64>) -> Result<Run> {
    let text: String = db
        .query_row(
            "SELECT content FROM workflow_run WHERE id=?1 OR ?1 IS NULL ORDER BY id DESC LIMIT 1",
            [id],
            |r| r.get(0),
        )
        .optional()?
        .context("no such run, use workflow_start")?;
    Ok(serde_json::from_str(&text)?)
}
fn store(db: &Connection, run: &Run) -> Result<()> {
    db.execute(
        "UPDATE workflow_run SET content=?1 WHERE id=?2",
        rusqlite::params![serde_json::to_string(run)?, run.id],
    )?;
    Ok(())
}

fn seed(tx: &Connection, catalog: Catalog) -> Result<()> {
    for s in catalog.skills {
        save_entry(tx, "skill", &s.id, &s)?;
    }
    for t in catalog.tasks {
        save_entry(tx, "task", &t.id, &t)?;
    }
    for w in catalog.workflows {
        tx.execute(
            "INSERT INTO workflow_definition(kind,id,content) VALUES('workflow',?1,?2)
             ON CONFLICT(kind,id) DO NOTHING",
            [&w.id, &serde_json::to_string(&w)?],
        )?;
    }
    Ok(())
}
