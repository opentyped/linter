use super::*;

#[test]
fn missing_and_corrupt_runs_are_distinct() -> Result<()> {
    let db = Connection::open_in_memory()?;
    schema::install(&db)?;
    let missing = read_run(&db, Some(1)).err().context("expected missing run")?;
    assert_eq!(Error::from(missing).kind, Kind::NotFound);
    db.execute("INSERT INTO workflow_run(content) VALUES('private data')", [])?;
    let invalid = read_run(&db, None).err().context("expected corrupt run")?;
    let failure = Error::from(invalid);
    assert_eq!(failure.kind, Kind::Internal);
    assert!(!failure.message.contains("private"));
    Ok(())
}

#[test]
fn database_contention_keeps_the_private_cause() {
    let busy = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY);
    let error = storage(rusqlite::Error::SqliteFailure(busy, Some("private".into())));
    let failure = Error::from(error);
    let driver = failure.find::<rusqlite::Error>();
    assert_eq!(
        driver.and_then(rusqlite::Error::sqlite_error_code),
        Some(rusqlite::ErrorCode::DatabaseBusy)
    );
    assert_eq!(failure.kind, Kind::Unavailable);
    assert!(!failure.message.contains("private"));
}

fn previous_project() -> Result<Project> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(
        "CREATE TABLE workflow_run (id INTEGER PRIMARY KEY, content TEXT NOT NULL) STRICT;",
    )?;
    let catalog = bootstrap::Bootstrap::seed()?;
    let mut run = Run::start(&catalog, "refactor", "previous".into(), "full".into())?;
    run.id = 1;
    db.execute("INSERT INTO workflow_run VALUES(1,?1)", [serde_json::to_string(&run)?])?;
    Ok(Project { db, directory: PathBuf::new() })
}

#[test]
fn cached_reads_preserve_old_snapshots() -> Result<()> {
    let project = previous_project()?;
    let db = &project.db;
    let original: String = db.query_row("SELECT content FROM workflow_run", [], |r| r.get(0))?;
    assert_eq!(project.runs()?[0].status, "pending");
    assert!(db.table_exists(None, "workflow_progress")?);
    let snapshot: String = db.query_row("SELECT content FROM workflow_run", [], |r| r.get(0))?;
    assert_eq!(original, snapshot);
    let before = db.total_changes();
    db.execute_batch("PRAGMA query_only=ON;")?;
    assert_eq!(project.runs()?[0].name, "refactor");
    db.execute_batch("PRAGMA query_only=OFF;")?;
    assert_eq!(db.total_changes(), before);
    Ok(())
}

#[test]
fn examples_are_required_on_edit_without_rewriting_historical_tasks() -> Result<()> {
    let mut project = previous_project()?;
    initialize(&mut project.db)?;
    project.db.execute_batch(
        "UPDATE workflow_definition SET content=json_remove(content,'$.example') WHERE kind='task';
         UPDATE workflow_run SET content=json_remove(content,'$.items[0].task.example');",
    )?;
    let old = project.status(Some(1))?;
    let mut task = old.items[0].task.clone();
    assert!(task.example.is_empty());
    let historical = project.start("refactor", "Legacy".into(), "full".into())?;
    assert!(historical.items[0].task.example.is_empty());
    let error = project.save(&Definition::Task(task.clone())).unwrap_err();
    assert_eq!(Error::from(error).kind, Kind::InvalidArgument);
    task.example = "- **Input** `src/pay.rs` creates a receipt.\n\n- **Action** Trace checkout.\n- **Result** The exporter gets the receipt.".into();
    project.save(&Definition::Task(task))?;
    initialize(&mut project.db)?;
    let seeded = project.start("refactor", "Refreshed".into(), "full".into())?;
    assert!(!seeded.items[0].task.example.is_empty());
    assert!(project.status(Some(1))?.items[0].task.example.is_empty());
    Ok(())
}

#[test]
fn old_writers_invalidate_only_the_updated_run() -> Result<()> {
    let project = previous_project()?;
    let db = &project.db;
    project.runs()?;
    db.execute(
        "INSERT INTO workflow_run SELECT 2,json_set(content,'$.id',2) FROM workflow_run WHERE id=1",
        [],
    )?;
    assert_eq!(project.runs()?[0].id, 2);
    db.execute("UPDATE workflow_run SET content=json_set(content,'$.items[0].status','blocked') WHERE id=1",[])?;
    assert_eq!(db.query_row("SELECT id FROM workflow_progress", [], |r| r.get::<_, i64>(0))?, 2);
    let summaries = project.runs()?;
    assert_eq!(summaries[0].status, "pending");
    assert_eq!(summaries[1].status, "blocked");
    db.execute("DELETE FROM workflow_run", [])?;
    assert!(project.runs()?.is_empty());
    assert_eq!(
        db.query_row("SELECT count(*) FROM workflow_progress", [], |r| r.get::<_, i64>(0))?,
        0
    );
    Ok(())
}

#[test]
fn rejected_backfill_never_commits_partial_results() -> Result<()> {
    let project = previous_project()?;
    project.db.execute("INSERT INTO workflow_run VALUES(2,'broken')", [])?;
    assert!(project.runs().is_err());
    assert!(!project.db.table_exists(None, "workflow_progress")?);
    project.db.execute("DELETE FROM workflow_run WHERE id=2", [])?;
    assert_eq!(project.runs()?.len(), 1);
    Ok(())
}

#[test]
fn transaction_owns_snapshot_and_progress_together() -> Result<()> {
    let mut project = previous_project()?;
    project.runs()?;
    let mut run = project.status(Some(1))?;
    run.items[0].status = "blocked".into();
    let tx = project.db.transaction()?;
    store(&tx, &run)?;
    assert_eq!(history::list(&tx)?[0].status, "blocked");
    tx.rollback()?;
    assert_eq!(project.status(Some(1))?.items[0].status, "pending");
    assert_eq!(project.runs()?[0].status, "pending");
    Ok(())
}

#[test]
fn legacy_setup_recovers_operations_without_rewriting_the_snapshot() -> Result<()> {
    let project = previous_project()?;
    let db = &project.db;
    let mut setup =
        Run::start(&bootstrap::Bootstrap::seed()?, "start_new", "setup".into(), "full".into())?;
    setup.id = 1;
    let mut stored = serde_json::to_value(setup)?;
    for item in stored["items"].as_array_mut().context("missing items")? {
        item.as_object_mut().context("missing item")?.remove("operation");
    }
    let original = stored.to_string();
    db.execute("UPDATE workflow_run SET content=?1 WHERE id=1", [&original])?;
    assert_eq!(history::pending_setup(db)?, Some(1));
    assert!(!schema::indexed(db)?);
    let restored = project.status(Some(1))?;
    assert_eq!(restored.items[0].operation.as_deref(), Some("interview"));
    assert!(!restored.marks().contains(&crate::Progress::Skipped));
    let after: String =
        db.query_row("SELECT content FROM workflow_run WHERE id=1", [], |r| r.get(0))?;
    assert_eq!(after, original);
    Ok(())
}

#[test]
fn confirmation_cannot_finish_an_ordinary_assignment() -> Result<()> {
    let mut project = previous_project()?;
    let before = project.status(Some(1))?.brief();
    let error = project
        .mark((1, 1), crate::Update::Approve, "confirmed".into())
        .err()
        .context("completed ordinary task")?;
    assert_eq!(Error::from(error).kind, Kind::FailedPrecondition);
    assert_eq!(project.status(Some(1))?.brief(), before);
    Ok(())
}

#[test]
fn foreign_database_is_not_a_seed_target() -> Result<()> {
    use std::fs;
    let root = std::env::temp_dir().join(format!("workflow-foreign-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("stopslop"))?;
    let path = root.join(arch::DATABASE);
    Connection::open(&path)?.execute_batch("CREATE TABLE private(data TEXT)")?;
    let original = fs::read(&path)?;
    let opened = Project::open(&root).map(drop);
    let seeded = Project::seed(&root).map(drop);
    let after = fs::read(&path)?;
    fs::remove_dir_all(root)?;
    for result in [opened, seeded] {
        let failure = Error::from(result.unwrap_err());
        assert_eq!(failure.kind, Kind::FailedPrecondition);
        assert!(!failure.message.contains("seed") && !failure.message.contains("private"));
    }
    assert_eq!(original, after);
    Ok(())
}

#[test]
fn only_completed_changes_prompt_package_and_scope_reviews() -> Result<()> {
    let mut project = Project { db: Connection::open_in_memory()?, directory: PathBuf::new() };
    initialize(&mut project.db)?;
    let mut changes = 0;
    for mode in ["plan", "review", "skip"].into_iter().chain(["full"; 10]) {
        let mut run = project.start("refactor", "change".into(), mode.replace("skip", "full"))?;
        if mode == "full" {
            changes += 1;
        }
        for item in &mut run.items {
            let skip = mode == "skip" && item.task.id == design::IMPLEMENTATION;
            item.status = if skip { "skipped" } else { "done" }.into();
        }
        let tx = project.db.transaction()?;
        store(&tx, &run)?;
        tx.commit()?;
        let answer = project.status(Some(run.id))?.brief();
        let expected = match changes {
            5 => Some("packages"),
            10 => Some("scope"),
            _ => None,
        };
        assert_eq!(answer["next"]["name"].as_str(), expected, "after {changes} changes");
        if changes == 5 {
            project.start("packages", "review".into(), "plan".into())?;
            assert_eq!(project.status(Some(run.id))?.next_workflow.as_deref(), expected);
            let review = project.start("packages", "review".into(), "full".into())?;
            assert!(review.items.iter().any(|i| i.task.id == "change/annotations"));
            assert!(project.status(Some(run.id))?.next_workflow.is_none());
        }
    }
    let last = project.status(None)?.id;
    project.start("scope", "review".into(), "plan".into())?;
    assert_eq!(project.status(Some(last))?.next_workflow.as_deref(), Some("scope"));
    project.start("scope", "review".into(), "full".into())?;
    assert_eq!(project.status(Some(last))?.next_workflow.as_deref(), Some("packages"));
    project.delete("workflow", "packages")?;
    assert!(project.status(Some(last))?.next_workflow.is_none());
    Ok(())
}
