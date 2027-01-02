//! Real Git checkouts with a dirty index and independently submitted group edits.
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use workflow::{
    Apply, Brief, Changes, Claim, Consolidate, Definition, Project, ReadOutput, Run, Start, Submit,
};

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git").current_dir(root).args(args).output()?;
    ensure!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    Ok(String::from_utf8(out.stdout)?)
}

fn task(id: &str, outputs: &Value) -> Value {
    json!({"id":id,"description":"Repair a record and prove its count.","when":"A file contains records.",
           "instructions":"Write one entry per line and report the count.","skills":[],
           "done":"- **Deliverable** Correct records.\n- **Check** Count lines.",
           "example":"- **Input** `records.txt` has two lines.\n- **Action** Write a third.\n- **Result** Three lines.",
           "outputs":outputs})
}

fn setup(dir: &Path, stages: &Value) -> Result<Project> {
    git(dir, &["init", "-q"])?;
    fs::write(dir.join("notes.txt"), "staged\n")?;
    git(dir, &["add", "notes.txt"])?;
    fs::write(dir.join("notes.txt"), "unstaged\n")?;
    fs::write(dir.join("a.txt"), "initial\n")?;
    let root = Project::init(dir)?;
    let project = Project::open(&root)?;
    let count = json!({"type":"data","description":"The number of entries.","schema":{"type":"integer","minimum":1}});
    let patch = json!({"type":"patch","description":"Corrected lines."});
    let details = json!({"type":"data","optional":true,"description":"Exceptions when needed.","schema":{"type":"string","minLength":1}});
    for value in [
        task("change/records", &json!({"count":count,"files":patch,"details":details})),
        task("describe/records", &json!({"count":count})),
        json!({"id":"records","description":"Clean up test records.","stages":stages}),
    ] {
        project.library().save(&serde_json::from_value::<Definition>(value)?)?;
    }
    Ok(project)
}

fn begin(project: &Project) -> Result<Run> {
    Start {
        name: "records".into(),
        request: "Repair the records".into(),
        mode: None,
        previous_run: None,
    }
    .execute(project)
}

fn claim(project: &Project, assignment: &str, agent: &str) -> Result<Brief> {
    Claim { assignment: assignment.to_owned(), agent: agent.into(), select: None }.execute(project)
}

fn submit(brief: &Brief) -> Submit {
    let mut input = Submit {
        assignment: brief.assignment.clone(),
        position: brief.current.position,
        outputs: [("count".into(), json!(1))].into(),
        omitted: std::collections::BTreeMap::new(),
        blocked: None,
    };
    if brief.current.task.outputs.contains_key("details") {
        input.omitted.insert("details".into(), "No exceptions".into());
    }
    input
}

fn summary(id: &str, reviews: &Value) -> Result<Consolidate> {
    Ok(serde_json::from_value(json!({"assignment":id,"reviews":reviews,
        "handoff":{"decision":"Each entry is on one line.","action":"Counted final lines.","next":"Review the merged entries."}}))?)
}

fn checkout(brief: &Brief) -> Result<&Path> {
    Ok(Path::new(brief.workspace.worktree.as_deref().context("missing worktree")?))
}

#[test]
fn parallel_checkpoints_require_real_evidence_and_apply_without_staging() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let project = setup(
        root,
        &json!([
            {"name":"write","groups":[
                {"name":"first","objective":"Update A.","tasks":["change/records"],"scope":["a.txt"],"publish":["change/records.files"]},
                {"name":"second","objective":"Create B.","tasks":["change/records"],"scope":["b.txt"]}]},
            {"name":"verify","groups":[{"name":"audit","objective":"Review A and B.","tasks":["describe/records"]}]}
        ]),
    )?;
    let run = begin(&project)?;
    let groups = &run.stages[0].assignments;
    let a = claim(&project, &groups[0].id, "first")?;
    let b = claim(&project, &groups[1].id, "second")?;
    let master = &groups[2].id;
    claim(&project, master, "lead").unwrap_err();
    let left = checkout(&a)?;
    let right = checkout(&b)?;
    assert_ne!(left, right);
    assert_eq!(fs::read_to_string(left.join("notes.txt"))?, "unstaged\n");
    fs::write(left.join("a.txt"), "corrected\n")?;
    assert_eq!(fs::read_to_string(right.join("a.txt"))?, "initial\n");
    workflow::cancel(&project, run.header.id).unwrap_err();
    verify_submissions(&project, &a, left)?;
    submit(&b).execute(&project).unwrap_err();
    fs::write(right.join("b.txt"), "second\n")?;
    submit(&b).execute(&project)?;
    assert!(!right.exists());
    claim(&project, master, "second").unwrap_err();
    let merged = claim(&project, master, "lead")?;
    let path = checkout(&merged)?;
    assert_eq!(fs::read_to_string(path.join("a.txt"))?, "corrected\n");
    assert!(path.join("b.txt").exists());
    summary(master, &json!({"first":"Good."}))?.execute(&project).unwrap_err();
    fs::remove_file(path.join("b.txt"))?;
    let dropped = summary(master, &json!({"first":"Kept.", "second":"Omitted."}))?
        .execute(&project)
        .unwrap_err();
    ensure!(dropped.to_string().contains("required patch"), "{dropped:#}");
    assert!(path.is_dir());
    fs::write(path.join("b.txt"), "second\n")?;
    let mut pause = submit(&merged);
    pause.outputs.clear();
    pause.blocked = Some("Missing confirmation of the second line.".into());
    let paused = pause.execute(&project)?;
    assert_eq!(paused.stages[0].assignments[2].status, "blocked");
    claim(&project, master, "lead")?;
    let state = summary(master, &json!({"first":"Verified A.","second":"Verified B."}))?
        .execute(&project)?;
    assert!(!path.exists());
    let finished = audit_snapshot(&project, &state, root)?;
    apply_review(&project, finished, root)
}

fn verify_submissions(project: &Project, a: &Brief, left: &Path) -> Result<()> {
    let mut input = submit(a);
    input.outputs.insert("count".into(), json!(0));
    input.execute(project).err().context("accepted count below schema minimum")?;
    input.outputs.insert("count".into(), json!(1));
    input.outputs.insert("files".into(), json!("pretend.patch"));
    input.execute(project).err().context("accepted user-supplied patch")?;
    input.outputs.remove("files");
    fs::write(left.join("bad.txt"), "outside")?;
    input.execute(project).err().context("accepted out-of-scope edit")?;
    fs::remove_file(left.join("bad.txt"))?;
    let large = "π-record".repeat(9000);
    input.omitted.clear();
    input.execute(project).err().context("accepted silent omission")?;
    input.outputs.insert("details".into(), json!(large));
    let state = input.execute(project)?;
    assert!(!left.exists());
    let attempts = &state.stages[0].assignments[0].tasks[0].attempts;
    assert_eq!(attempts.len(), 5);
    assert!(attempts[..4].iter().all(|a| a.verdict == "rejected"));

    read_large_result(project, &attempts[4], &large)?;
    input.execute(project).err().context("accepted duplicate submission")?;
    Ok(())
}

fn read_large_result(
    project: &Project,
    accepted: &workflow::Submission,
    large: &str,
) -> Result<()> {
    let output =
        accepted.outputs.iter().find(|o| o.name == "details").context("missing details")?;
    let mut text = String::new();
    let mut offset = None;
    loop {
        let page = ReadOutput { output: output.id, offset, limit: Some(8191) }.execute(project)?;
        text += &page.text;
        offset = page.next;
        if offset.is_none() {
            break;
        }
    }
    assert_eq!(serde_json::from_str::<String>(&text)?, large);

    Ok(())
}

fn audit_snapshot(project: &Project, merged: &Run, root: &Path) -> Result<Run> {
    let audit = &merged.stages[1].assignments;
    assert_eq!(audit.len(), 1);
    let reviewer = claim(project, &audit[0].id, "auditor")?;
    assert!(!reviewer.inputs.keys().any(|k| k.contains("first.change/records.details")));
    assert!(reviewer.inputs.keys().any(|k| k.ends_with(".handoff")));
    assert!(checkout(&reviewer)?.join("b.txt").exists());
    assert!(!root.join("b.txt").exists());
    let state = submit(&reviewer).execute(project)?;
    assert!(!checkout(&reviewer)?.exists());
    assert_eq!(state.stages[1].snapshot, merged.stages[0].snapshot);
    assert_eq!(state.header.status, "review");
    Ok(state)
}

fn apply_review(project: &Project, state: Run, root: &Path) -> Result<()> {
    let changes = Changes {
        run: state.header.id,
        stage: Some(1),
        assignment: None,
        summary: true,
        limit: None,
        offset: None,
    }
    .execute(project)?;
    assert!(
        changes.text.contains("a.txt")
            && changes.text.contains("b.txt")
            && !changes.text.contains("notes.txt")
    );
    let cmd = Apply {
        run: state.header.id,
        snapshot: state.stages[1].snapshot.clone().context("missing snapshot")?,
    };
    let mut invalid = cmd.clone();
    invalid.snapshot = state.baseline;
    invalid.execute(project).err().context("accepted unreviewed snapshot")?;
    assert_eq!(cmd.execute(project)?.header.status, "applied");
    assert_eq!(fs::read_to_string(root.join("a.txt"))?, "corrected\n");
    assert_eq!(fs::read_to_string(root.join("b.txt"))?, "second\n");
    assert_eq!(git(root, &["show", ":notes.txt"])?, "staged\n");
    assert_eq!(fs::read_to_string(root.join("notes.txt"))?, "unstaged\n");
    assert_eq!(git(root, &["ls-files"])?, "notes.txt\n");
    assert_eq!(git(root, &["worktree", "list", "--porcelain"])?.matches("worktree ").count(), 1);
    workflow::forget(project, state.header.id)?;
    assert!(git(root, &["for-each-ref", "refs/stopslop/"])?.is_empty());
    assert!(project.runs()?.is_empty());
    Ok(())
}

fn run_database(root: &Path) -> Result<rusqlite::Connection> {
    store::open_existing_project(
        root,
        store::ProjectAccess::ReadWrite,
        std::time::Duration::from_secs(5),
    )?
    .context("missing run database")
}

#[test]
fn independent_design_cannot_read_a_competing_proposal_in_the_same_assignment() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let stages = json!([{"name":"blind","groups":[{
        "name":"design","objective":"Compare designs.","context":"blind",
        "tasks":["design/architecture","design/independent"]
    }]}]);
    let error = setup(dir.path(), &stages).err().context("shared assignment accepted")?;
    assert!(format!("{error:#}").contains("blind group of its own"), "{error:#}");
    Ok(())
}

#[test]
fn a_scope_report_preserves_markdown_and_checks_each_path_in_the_list() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([{"name":"scope","groups":[{
            "name":"desk","objective":"Find the affected records.",
            "scope":["a.txt","missing"],"tasks":["describe/scope"]
        }]}]),
    )?;
    let run = begin(&project)?;
    let brief = claim(&project, &run.stages[0].assignments[0].id, "reader")?;
    let mut input = submit(&brief);
    let summary = "  ## Résumé\n\n- Preserve `a.txt`.\n";
    input.outputs = [("summary".into(), json!(summary))].into();
    for paths in [json!(["missing"]), json!(["a.txt", "notes.txt"]), json!(["a.txt", "a.txt"])] {
        input.outputs.insert("files".into(), paths);
        let err = input.execute(&project).unwrap_err();
        assert!(format!("{err:#}").contains("unknown, repeated or out-of-scope"), "{err:#}");
    }
    input.outputs.insert("files".into(), json!(["a.txt"]));
    let finished = input.execute(&project)?;
    let task = &finished.stages[0].assignments[0].tasks[0];
    let last = task.attempts.last().context("missing accepted scope")?;
    assert_eq!(last.verification["checks"][0]["verified"], 1);
    let report = last.outputs.iter().find(|o| o.name == "summary").context("missing summary")?;
    let read = ReadOutput { output: report.id, offset: None, limit: None };
    let page = read.execute(&project)?;
    assert_eq!(page.kind.as_deref(), Some("text"));
    assert_eq!(page.text, summary);
    assert_eq!(read.rendered(&project, |_| "rendered JSON".into())?.text, summary);
    Ok(())
}

#[test]
fn direct_submission_rolls_back_if_the_next_stage_cannot_open() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([
            {"name":"write","groups":[{"name":"fix","objective":"Update A.",
                "tasks":["change/records"],"publish":["change/records.files"]}]},
            {"name":"verify","groups":[{"name":"audit","objective":"Read A.",
                "tasks":["describe/records"]}]}
        ]),
    )?;
    let run = begin(&project)?;
    let writer = claim(&project, &run.stages[0].assignments[0].id, "writer")?;
    let path = checkout(&writer)?.join("a.txt");
    fs::write(&path, "corrected\n")?;
    let input = submit(&writer);
    let db = run_database(dir.path())?;
    db.execute_batch(
        "CREATE TRIGGER fail_verify BEFORE INSERT ON workflow_stage WHEN NEW.name = 'verify'
         BEGIN SELECT RAISE(ABORT, 'cannot start verification'); END;",
    )?;
    let error = input.execute(&project).unwrap_err();
    ensure!(error.to_string().contains("cannot start verification"), "{error:#}");
    let pending = project.status(Some(run.header.id))?;
    assert_eq!(pending.stages[0].status, "active");
    assert!(pending.stages[0].snapshot.is_none());
    assert!(pending.stages[0].assignments[0].tasks[0].attempts.is_empty());
    assert_eq!(pending.stages[1].status, "queued");
    assert_eq!(fs::read_to_string(&path)?, "corrected\n");

    db.execute_batch("DROP TRIGGER fail_verify")?;
    let next = input.execute(&project)?;
    assert!(!path.exists());
    assert_eq!(next.stages[0].assignments[0].tasks[0].attempts.len(), 1);
    assert_eq!(next.stages[0].snapshot.as_ref(), Some(&next.stages[1].baseline));
    let reader = claim(&project, &next.stages[1].assignments[0].id, "auditor")?;
    assert_eq!(reader.inputs.len(), 1);
    assert!(reader.inputs.contains_key("write.fix.change/records.files"));
    assert_eq!(submit(&reader).execute(&project)?.header.status, "review");
    Ok(())
}

#[test]
fn saved_runs_without_a_review_policy_still_coordinate_later_single_groups() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let project = setup(
        root,
        &json!([
            {"name":"counts","groups":[
                {"name":"first","objective":"Count A.","tasks":["describe/records"]},
                {"name":"second","objective":"Count notes.","tasks":["describe/records"]}]},
            {"name":"verify","groups":[
                {"name":"audit","objective":"Check both counts.","tasks":["describe/records"]}]}
        ]),
    )?;
    let mut copy = project
        .library()
        .catalog()?
        .tasks
        .into_iter()
        .find(|t| t.id == "evaluate/consolidation")
        .context("missing lead task")?;
    copy.id = "describe/records".into();
    project.library().save(&Definition::Task(copy))?;
    let count =
        |brief: &Brief| {
            let mut reader = submit(brief);
            reader.outputs = [("handoff".into(), json!({
            "decision":"Keep the record.", "action":"Counted one entry.", "next":"Review it."
        }))].into();
            reader
        };
    let run = begin(&project)?;
    let id = run.header.id;
    assert_eq!(project.preview_run(id, "verify")?.assignments.len(), 1);
    drop(project);

    // Both schedulers save the same first stage and freeze the consolidation task.
    let db = run_database(root)?;
    db.execute(
        "UPDATE workflow_run SET definition=json_remove(definition, '$.review', '$.lead') WHERE id=?1",
        [id.to_string()],
    )?;
    drop(db);

    let project = Project::open(root)?;
    let preview = project.preview_run(id, "verify")?;
    assert_eq!(preview.assignments.len(), 2);
    assert_eq!(preview.assignments[1].group, "coordinator");
    assert_eq!(preview.assignments[1].task.id, "evaluate/consolidation");
    let groups = &run.stages[0].assignments;
    for group in &groups[..2] {
        let reader = claim(&project, &group.id, &group.name)?;
        count(&reader).execute(&project)?;
    }
    let lead = claim(&project, &groups[2].id, "lead")?;
    let next = summary(&lead.assignment, &json!({"first":"One record.","second":"One note."}))?
        .execute(&project)?;
    let audit = &next.stages[1].assignments;
    let reader = claim(&project, &audit[0].id, "reader")?;
    let pending = count(&reader).execute(&project)?;
    assert_eq!(pending.stages[1].status, "active");
    assert_eq!(pending.stages[1].assignments[1].status, "ready");
    let lead = claim(&project, &audit[1].id, "lead")?;
    assert!(lead.workspace.worktree.is_none());
    let done =
        summary(&lead.assignment, &json!({"audit":"Both counts checked."}))?.execute(&project)?;
    assert_eq!(done.header.status, "complete");
    Ok(())
}

#[test]
fn combining_independent_prices_in_one_file_requires_both_patches() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let project = setup(
        root,
        &json!([{"name":"prices","groups":[
            {"name":"east","objective":"Raise Boston to 5.","tasks":["change/records"]},
            {"name":"west","objective":"Raise Seattle to 6.","tasks":["change/records"]}]}]),
    )?;
    let original = "Boston=1\nPhilly=3\nDenver=4\nDallas=3\nSeattle=2\n";
    let east = original.replace("Boston=1", "Boston=5");
    let west = original.replace("Seattle=2", "Seattle=6");
    let both = east.replace("Seattle=2", "Seattle=6");
    fs::write(root.join("prices.ini"), original)?;
    let run = begin(&project)?;
    let groups = &run.stages[0].assignments;
    for (group, prices) in groups[..2].iter().zip([&east, &west]) {
        let writer = claim(&project, &group.id, &group.name)?;
        fs::write(checkout(&writer)?.join("prices.ini"), prices)?;
        let mut report = submit(&writer);
        report.outputs.insert("count".into(), json!(prices.lines().count()));
        report.execute(&project)?;
    }

    let lead = claim(&project, &groups[2].id, "editor")?;
    let merged = checkout(&lead)?.join("prices.ini");
    assert_eq!(fs::read_to_string(&merged)?, both);
    let review = summary(&lead.assignment, &json!({"east":"Boston at 5.","west":"Seattle at 6."}))?;
    // The file still differs from the baseline even after losing the entire eastern patch.
    fs::write(&merged, &west)?;
    let lost = review.execute(&project).unwrap_err();
    ensure!(lost.to_string().contains("required patch"), "{lost:#}");
    assert_eq!(fs::read_to_string(&merged)?, west);
    fs::write(&merged, &both)?;
    let ready = review.execute(&project)?;
    assert_eq!(ready.header.status, "review");
    assert_eq!(fs::read_to_string(root.join("prices.ini"))?, original);
    Apply {
        run: run.header.id,
        snapshot: ready.stages[0].snapshot.clone().context("missing reviewed prices")?,
    }
    .execute(&project)?;
    assert_eq!(fs::read_to_string(root.join("prices.ini"))?, both);
    Ok(())
}

#[test]
fn conflict_stays_in_checkout_until_coordinator_resolves_it() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([{"name":"fix","groups":[
            {"name":"left","objective":"Update A.","tasks":["change/records"]},
            {"name":"right","objective":"Correct A.","tasks":["change/records"]}]}]),
    )?;
    let run = begin(&project)?;
    let groups = &run.stages[0].assignments;
    for item in &groups[..2] {
        let brief = claim(&project, &item.id, &item.name)?;
        fs::write(checkout(&brief)?.join("a.txt"), format!("{}\n", item.name))?;
        submit(&brief).execute(&project)?;
    }
    let id = &groups[2].id;
    let conflict = claim(&project, id, "editor")?;
    assert_eq!(conflict.workspace.conflicts, ["a.txt"]);
    let command = summary(id, &json!({"left":"Use first.","right":"Use both."}))?;
    command.execute(&project).unwrap_err();
    let root = checkout(&conflict)?;
    assert_eq!(fs::read_to_string(dir.path().join("a.txt"))?, "initial\n");
    fs::write(root.join("a.txt"), "left\nright\n")?;
    git(root, &["add", "a.txt"])?;
    assert!(claim(&project, id, "editor")?.workspace.conflicts.is_empty());
    let state = command.execute(&project)?;
    assert_eq!(state.header.status, "review");
    assert!(!root.exists());
    let patch = Changes {
        run: run.header.id,
        stage: None,
        assignment: None,
        summary: false,
        offset: None,
        limit: None,
    }
    .execute(&project)?;
    assert!(patch.text.contains("+left\n+right"));
    workflow::cancel(&project, run.header.id)?;
    assert_eq!(fs::read_to_string(dir.path().join("a.txt"))?, "initial\n");
    Ok(())
}

#[test]
fn checked_documents_and_notes_travel_in_the_same_patch() -> Result<()> {
    use store::{
        annotations::{self, AnnotationTarget, Scope},
        docs,
    };
    let root = tempfile::tempdir()?;
    let project = setup(
        root.path(),
        &json!([{"name":"review","groups":[
            {"name":"notes","objective":"Write and link evidence.","tasks":["change/records"]}]}]),
    )?;
    project.library().save(&serde_json::from_value(task("change/records",&json!({
        "issue":{"type":"annotations","description":"An existing note or the new run's review."},
        "doc":{"type":"document","template":"process","description":"Review decision."}
    })))?)?;
    let folder = root.path().join("incoming");
    fs::create_dir(&folder)?;
    fs::write(folder.join("batch.txt"), "one\n")?;
    let run = begin(&project)?;
    let groups = &run.stages[0].assignments;
    let brief = claim(&project, &groups[0].id, "writer")?;
    let checkout = checkout(&brief)?;
    let note = json!({"id":"records","template":"process","location":".","folders":["incoming"],
        "body":"# Records\n\n## Steps\n\nRead each batch file.\n\n## Checks\n\nOne line per record.\n"});
    docs::save(checkout, serde_json::from_value(note)?)?;
    let target = AnnotationTarget::read(checkout, "a.txt".into(), Scope::File)?;
    let id = annotations::save(
        checkout,
        &serde_json::from_value(json!({
            "path":"a.txt","scope":"file","group":"review","note":"Check newlines.",
            "workflow_id":run.header.id,"source_revision":target.source_revision
        }))?,
    )?
    .content
    .id;
    let mut command = submit(&brief);
    command.outputs = [("issue".into(), json!([id])), ("doc".into(), json!("records"))].into();
    fs::write(checkout.join("a.txt"), "other\n")?;
    command.execute(&project).unwrap_err();
    fs::write(checkout.join("a.txt"), "initial\n")?;
    let ready = command.execute(&project)?;
    assert!(!checkout.exists());
    assert_eq!(ready.header.status, "review");
    docs::Markdown::read(root.path(), "records").unwrap_err();
    let apply = Apply {
        run: run.header.id,
        snapshot: ready.stages[0].snapshot.clone().context("missing result")?,
    };
    fs::write(root.path().join("a.txt"), "local\n")?;
    let stale = apply.execute(&project).unwrap_err();
    ensure!(stale.to_string().contains(&id.to_string()), "{stale:#}");
    fs::write(root.path().join("a.txt"), "initial\n")?;
    let arrived = folder.join("new.txt");
    fs::write(&arrived, "two\n")?;
    let stale = apply.execute(&project).unwrap_err();
    ensure!(stale.to_string().contains("records"), "{stale:#}");
    assert!(!root.path().join(annotations::path(id)).exists());
    fs::remove_file(arrived)?;
    apply.execute(&project)?;
    workflow::forget(&project, run.header.id)?;
    drop(project);
    fs::remove_dir_all(root.path().join(".stopslop/local"))?;
    Project::open(root.path())?;
    assert!(docs::Markdown::read(root.path(), "records")?.body.contains("per record"));
    let annotation = annotations::Annotation::read(root.path(), id)?;
    assert_eq!(annotation.content.workflow_id, Some(run.header.id));
    assert!(!annotation.stale);
    Ok(())
}

#[test]
fn revising_blocked_work_releases_only_clean_checkouts() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([{"name":"fix","groups":[
        {"name":"write","objective":"Fix records.","tasks":["change/records"]}]}]),
    )?;
    let mut run = begin(&project)?;
    for index in 1..=5 {
        let id = run.header.id;
        let item = &run.stages[0].assignments[0].id;
        let brief = claim(&project, item, "writer")?;
        let path = checkout(&brief)?;
        let block = Submit {
            assignment: brief.assignment.clone(),
            position: 1,
            outputs: std::collections::BTreeMap::new(),
            omitted: std::collections::BTreeMap::new(),
            blocked: Some("Clarify what to count".into()),
        };
        block.execute(&project)?;
        let restart = Start {
            name: "records".into(),
            request: format!("Count records of type {index}"),
            mode: None,
            previous_run: Some(id),
        };
        if index == 1 {
            fs::write(path.join("unsubmitted.txt"), "draft")?;
            restart.execute(&project).unwrap_err();
            assert_eq!(fs::read_to_string(path.join("unsubmitted.txt"))?, "draft");
            fs::remove_file(path.join("unsubmitted.txt"))?;
        }
        run = restart.execute(&project)?;
        assert!(!path.exists());
        assert_eq!(project.status(Some(id))?.header.status, "superseded");
        restart.execute(&project).unwrap_err();
        workflow::forget(&project, id)?;
    }
    workflow::cancel(&project, run.header.id)?;
    Ok(())
}

#[test]
fn document_review_checks_every_edited_revision_against_its_stage() -> Result<()> {
    use store::docs;
    let project_dir = tempfile::tempdir()?;
    let project = setup(
        project_dir.path(),
        &json!([{"name":"edit","groups":[
        {"name":"review","objective":"Simplify two notes and correct the records.",
            "tasks":["change/documentation","change/records"]}]}]),
    )?;
    let mut existing = json!({"id":"first","template":"note","location":".","files":["a.txt"],"body":"# Records\n\nOne line per record.\n"});
    let initial = serde_json::to_value(docs::save(
        project_dir.path(),
        serde_json::from_value(existing.clone())?,
    )?)?;
    let run = begin(&project)?;
    let writers = &run.stages[0].assignments;
    let brief = claim(&project, &writers[0].id, "writer")?;
    let path = checkout(&brief)?;
    existing["revision"] = initial["revision"].clone();
    existing["body"] = json!("# Records\n\nOne per line.\n");
    let mut rows = Vec::new();
    for doc in [
        existing,
        json!({"id":"second","template":"note","location":".","files":["a.txt"],"body":"# Rows\n\nKeep blanks.\n"}),
    ] {
        let saved = serde_json::to_value(docs::save(path, serde_json::from_value(doc)?)?)?;
        let before = if rows.is_empty() { initial["words"].clone() } else { json!(0) };
        rows.push(json!({"id":saved["id"],"revision":saved["revision"],"before":before,"after":saved["words"],
            "disposition":"saved","usage":[],"checks":["Read the file and reviewed its first row."]}));
    }
    let mut request = Submit {
        assignment: brief.assignment.clone(),
        position: 1,
        outputs: std::collections::BTreeMap::new(),
        omitted: std::collections::BTreeMap::new(),
        blocked: None,
    };
    request.outputs.insert("revisions".into(), json!({"documents":[rows[0]],"blocked":[]}));
    request.execute(&project).unwrap_err();
    request.outputs.insert("revisions".into(), json!({"documents":rows,"blocked":[]}));
    request.outputs.get_mut("revisions").context("reviews")?["documents"][1]["revision"] =
        json!("fake");
    request.execute(&project).unwrap_err();
    request.outputs.insert("revisions".into(), json!({"documents":rows,"blocked":[]}));
    request.execute(&project)?;

    // The last patch must preserve the revisions already verified in this group.
    let final_task = submit(&project.brief(&brief.assignment)?);
    let second = path.join(docs::path("second"));
    let saved = fs::read_to_string(&second)?;
    fs::write(&second, saved.replace("Keep blanks.", "Drop blanks."))?;
    fs::write(path.join("b.txt"), "second\n")?;
    let stale = final_task.execute(&project).err().context("stale documents accepted")?;
    ensure!(stale.to_string().contains("second"), "{stale:#}");
    fs::write(second, saved)?;
    let review = final_task.execute(&project)?;
    assert_eq!(review.header.status, "review");
    assert!(!project_dir.path().join(".stopslop/documents/second.md").exists());
    workflow::cancel(&project, review.header.id)?;
    Ok(())
}

#[test]
fn applying_reviewed_docs_waits_for_the_linked_source_to_match() -> Result<()> {
    use store::docs;
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    git(root, &["init", "-q"])?;
    let project = Project::open(&Project::init(root)?)?;
    let source = root.join("price.py");
    let document = root.join(docs::path("pricing"));
    fs::write(&source, "PRICE = 1\n")?;
    let mut note = json!({"id":"pricing","template":"note","files":["price.py"],
        "body":"# Price\n\nAlways one.\n"});
    let initial = serde_json::to_value(docs::save(root, serde_json::from_value(note.clone())?)?)?;
    let original = fs::read(&document)?;
    let run = Start {
        name: "docs".into(),
        request: "Specify the price in dollars.".into(),
        mode: None,
        previous_run: None,
    }
    .execute(&project)?;
    let editing = audit_pricing(&project, &run.stages[0], &initial)?;
    let groups = &editing.stages[1].assignments;
    let writer = claim(&project, &groups[0].id, "writer")?;
    note["revision"] = initial["revision"].clone();
    note["body"] = json!("# Price\n\nAlways one dollar.\n");
    let saved = docs::save(checkout(&writer)?, serde_json::from_value(note)?)?;
    let revised = serde_json::to_value(saved)?;
    let revisions = json!({"documents":[{
        "id":"pricing","revision":revised["revision"],"before":initial["words"],
        "after":revised["words"],"disposition":"Clarified units.","usage":[],
        "checks":["Checked price.py."]
    }],"blocked":[]});
    let mut report = submit(&writer);
    report.outputs = [("revisions".into(), revisions)].into();
    let verification = report.execute(&project)?;
    let ready = audit_pricing(&project, &verification.stages[2], &revised)?;
    assert_eq!(ready.header.status, "review");
    let apply = Apply {
        run: ready.header.id,
        snapshot: ready.stages[2].snapshot.clone().context("missing reviewed documents")?,
    };

    // Only the linked source changed. Git can still merge the document cleanly.
    fs::write(&source, "PRICE = 20\n")?;
    let stale = apply.execute(&project).unwrap_err();
    ensure!(stale.to_string().contains("pricing"), "{stale:#}");
    assert_eq!(fs::read(&document)?, original);
    assert_eq!(fs::read_to_string(&source)?, "PRICE = 20\n");
    assert_eq!(project.status(Some(apply.run))?.header.status, "review");

    fs::write(&source, "PRICE = 1\n")?;
    assert_eq!(apply.execute(&project)?.header.status, "applied");
    assert_eq!(docs::read(root, Some("pricing"), None, None, None)?, revised);
    Ok(())
}

fn audit_pricing(project: &Project, stage: &workflow::StageState, expected: &Value) -> Result<Run> {
    assert_eq!(stage.assignments.len(), 1);
    let group = &stage.assignments[0];
    let reader = claim(project, &group.id, "reader")?;
    let current = store::docs::read(checkout(&reader)?, Some("pricing"), None, None, None)?;
    assert_eq!(&current, expected);
    assert_eq!(current["stale"], false);
    let audit = json!("Pricing still promises one dollar. The amount matches the source.");
    let mut report = submit(&reader);
    report.outputs = [("audit".into(), audit)].into();
    report.execute(project)
}

#[test]
fn rejection_leaves_edits_and_index_intact_until_explicitly_reverted() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([{"name":"fix","groups":[
        {"name":"write","objective":"Update A.","tasks":["change/records"],"scope":["a.txt"]}]}]),
    )?;
    let run = begin(&project)?;
    let brief = claim(&project, &run.stages[0].assignments[0].id, "first")?;
    let path = checkout(&brief)?;
    let head = git(path, &["rev-parse", "HEAD"])?;
    fs::write(path.join("a.txt"), "in the index\n")?;
    git(path, &["add", "a.txt"])?;
    fs::write(path.join("a.txt"), "in the checkout\n")?;
    fs::write(path.join("outside.txt"), "out of scope\n")?;
    submit(&brief).execute(&project).unwrap_err();
    assert_eq!(git(path, &["rev-parse", "HEAD"])?, head);
    assert_eq!(git(path, &["show", ":a.txt"])?, "in the index\n");
    assert_eq!(fs::read_to_string(path.join("a.txt"))?, "in the checkout\n");
    workflow::cancel(&project, run.header.id).unwrap_err();
    fs::remove_file(path.join("outside.txt"))?;
    let local = path.join(".stopslop/local");
    fs::create_dir_all(&local)?;
    fs::write(local.join("unsubmitted.txt"), "keep this")?;
    let blocked = submit(&brief).execute(&project).unwrap_err();
    ensure!(blocked.to_string().contains("ignored"), "{blocked:#}");
    assert_eq!(git(path, &["rev-parse", "HEAD"])?, head);
    assert_eq!(git(path, &["show", ":a.txt"])?, "in the index\n");
    assert_eq!(fs::read_to_string(path.join("a.txt"))?, "in the checkout\n");
    assert_eq!(fs::read_to_string(local.join("unsubmitted.txt"))?, "keep this");
    fs::remove_file(local.join("unsubmitted.txt"))?;
    git(path, &["restore", "--source=HEAD", "--staged", "--worktree", "--", "a.txt"])?;
    workflow::cancel(&project, run.header.id)?;
    assert!(!path.exists());
    assert_eq!(git(dir.path(), &["show", ":notes.txt"])?, "staged\n");
    workflow::forget(&project, run.header.id)?;
    assert!(git(dir.path(), &["for-each-ref", "refs/stopslop/"])?.is_empty());
    Ok(())
}

#[test]
fn compare_publishes_only_the_chosen_patch_and_readers_share_its_checkout() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let project = setup(
        root,
        &json!([
            {"name":"choice","consolidation":"compare","groups":[
                {"name":"left","objective":"Spell out a number.","tasks":["change/records"]},
                {"name":"right","objective":"Use a numeral.","tasks":["change/records"]}]},
            {"name":"check","groups":[
                {"name":"read","objective":"Read the entry.","tasks":["describe/records"]},
                {"name":"count","objective":"Count the lines.","tasks":["describe/records"]}]}
        ]),
    )?;
    let run = begin(&project)?;
    let choices = &run.stages[0].assignments;
    for (group, text) in choices.iter().zip(["one\n", "1\n"]) {
        let writer = claim(&project, &group.id, &group.name)?;
        assert!(writer.inputs.is_empty());
        fs::write(checkout(&writer)?.join("a.txt"), text)?;
        submit(&writer).execute(&project)?;
        assert!(!checkout(&writer)?.exists());
    }
    let id = &choices[2].id;
    claim(&project, id, "editor").unwrap_err();
    let mut choose =
        Claim { assignment: id.clone(), agent: "editor".into(), select: Some("left".into()) };
    let editor = choose.execute(&project)?;
    assert_eq!(fs::read_to_string(checkout(&editor)?.join("a.txt"))?, "one\n");
    assert!(editor.inputs.keys().any(|k| k.starts_with("choice.right.")));
    choose.select = Some("right".into());
    choose.execute(&project).unwrap_err();
    let next = summary(id, &json!({"left":"Matches the style guide.","right":"Avoid numerals."}))?
        .execute(&project)?;
    let groups = &next.stages[1].assignments;
    let a = claim(&project, &groups[0].id, "reader")?;
    let b = claim(&project, &groups[1].id, "counter")?;
    assert_eq!(checkout(&a)?, checkout(&b)?);
    assert!(a.inputs.keys().any(|k| k.starts_with("choice.left.")));
    assert!(!b.inputs.keys().any(|k| k.starts_with("choice.right.")));
    submit(&a).execute(&project)?;
    assert_eq!(fs::read_to_string(checkout(&b)?.join("a.txt"))?, "one\n");
    submit(&b).execute(&project)?;
    assert!(!checkout(&a)?.exists());
    claim(&project, &groups[2].id, "auditor")?;
    let reviewed = summary(&groups[2].id, &json!({"read":"One word.","count":"One line."}))?
        .execute(&project)?;
    Apply {
        run: run.header.id,
        snapshot: reviewed.stages[1].snapshot.clone().context("missing final snapshot")?,
    }
    .execute(&project)?;
    assert_eq!(fs::read_to_string(root.join("a.txt"))?, "one\n");
    Ok(())
}

fn repairs() -> Value {
    json!({"name":"records","objective":"Repair both files.",
        "tasks":["change/records",{"task":"change/records","as":"second"}]})
}

fn retry_writer(project: &Project, run: &Run) -> Result<Run> {
    let writer = claim(project, &run.stages[0].assignments[0].id, "writer")?;
    let work = checkout(&writer)?;
    fs::write(work.join("a.txt"), "first\n")?;
    let first = submit(&writer).execute(project)?;
    assert_eq!(first.stages[0].status, "active");
    assert!(first.stages[0].snapshot.is_none());
    let second = submit(&project.brief(&writer.assignment)?);
    fs::write(work.join("a.txt"), "initial\n")?;
    let reversal = second.execute(project).err().context("reverted required patch accepted")?;
    ensure!(reversal.to_string().contains("required patch"), "{reversal:#}");
    assert_eq!(fs::read_to_string(work.join("a.txt"))?, "initial\n");
    fs::write(work.join("b.txt"), "second\n")?;
    let unrelated = second.execute(project).err().context("replaced required patch accepted")?;
    ensure!(unrelated.to_string().contains("required patch"), "{unrelated:#}");
    let rejected = project.status(Some(run.header.id))?;
    assert_eq!(rejected.stages[0].status, "active");
    assert!(rejected.stages[0].snapshot.is_none());
    assert_eq!(
        rejected.stages[0].assignments[0].checkpoint.snapshot,
        first.stages[0].assignments[0].checkpoint.snapshot
    );
    assert_eq!(project.brief(&writer.assignment)?.current.position, 2);
    fs::write(work.join("a.txt"), "first revised\n")?;
    let accepted = second.execute(project)?;
    let attempts = &accepted.stages[0].assignments[0].tasks[1].attempts;
    assert_eq!(attempts.len(), 3);
    assert!(attempts[..2].iter().all(|a| a.verdict == "rejected"));
    assert_eq!(attempts[2].verdict, "passed");
    assert!(!work.exists());
    Ok(accepted)
}

#[test]
fn sequential_repairs_publish_the_last_verified_checkpoint_for_owner_review() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(dir.path(), &json!([{"name":"fix","groups":[repairs()]}]))?;
    let run = begin(&project)?;
    assert_eq!(run.stages[0].assignments.len(), 1);
    let ready = retry_writer(&project, &run)?;
    let stage = &ready.stages[0];
    assert_eq!(stage.status, "complete");
    assert_eq!(stage.assignments.len(), 1);
    let group = &stage.assignments[0];
    assert_eq!(group.role, "group");
    assert_eq!(group.status, "complete");
    assert_eq!(stage.snapshot, group.checkpoint.snapshot);
    assert_eq!(group.tasks.len(), 2);
    for task in &group.tasks {
        let accepted = task.attempts.last().context("missing submission")?;
        assert!(!accepted.outputs.iter().any(|o| matches!(o.name.as_str(), "reviews" | "handoff")));
    }
    apply_repairs(&project, dir.path(), &ready)
}

#[test]
fn required_edits_survive_writer_and_coordinator_retries() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let project = setup(
        dir.path(),
        &json!([{"name":"fix","groups":[repairs(),
            {"name":"audit","objective":"Count the original records.","tasks":["describe/records"]}]}]),
    )?;
    let run = begin(&project)?;
    let accepted = retry_writer(&project, &run)?;
    let groups = &accepted.stages[0].assignments;
    assert_eq!(groups[2].status, "waiting");
    let reader = claim(&project, &groups[1].id, "reader")?;
    submit(&reader).execute(&project)?;
    let lead = claim(&project, &groups[2].id, "editor")?;
    let merged = checkout(&lead)?;
    let review = summary(
        &lead.assignment,
        &json!({"records":"Verified both records.","audit":"One original line."}),
    )?;
    fs::remove_file(merged.join("b.txt"))?;
    fs::write(merged.join("a.txt"), "initial\n")?;
    let lost = review.execute(&project).unwrap_err();
    ensure!(lost.to_string().contains("required patch"), "{lost:#}");
    fs::write(merged.join("a.txt"), "first\n")?;
    let rollback = review.execute(&project).unwrap_err();
    ensure!(rollback.to_string().contains("required patch"), "{rollback:#}");
    fs::write(merged.join("a.txt"), "first revised\n")?;
    fs::write(merged.join("b.txt"), "second\n")?;
    let ready = review.execute(&project)?;
    apply_repairs(&project, dir.path(), &ready)
}

fn apply_repairs(project: &Project, root: &Path, ready: &Run) -> Result<()> {
    assert_eq!(ready.header.status, "review");
    assert_eq!(fs::read_to_string(root.join("a.txt"))?, "initial\n");
    Apply {
        run: ready.header.id,
        snapshot: ready.stages[0].snapshot.clone().context("missing reviewed edits")?,
    }
    .execute(project)?;
    assert_eq!(fs::read_to_string(root.join("a.txt"))?, "first revised\n");
    assert_eq!(fs::read_to_string(root.join("b.txt"))?, "second\n");
    Ok(())
}

#[test]
fn skipped_final_policy_decision_preserves_document_review_and_application() -> Result<()> {
    use hash::Sha256;
    use spec::{Lock, Spec, Stored as _};
    use store::docs;

    const POLICY: &str = "layer \"core\" \"src\" { describe std \"Records\" }\n";
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let project = setup(
        root,
        &json!([
            {"name":"review","groups":[
                {"name":"notes","objective":"Review records.","tasks":["change/documentation"]},
                {"name":"policy","objective":"Check coverage.","context":"report",
                    "tasks":["design/specification"]}]},
            {"name":"approval","when":"policy_changed","groups":[
                {"name":"owner","objective":"Approve changes.","context":"report",
                    "tasks":["design/approval"]}]}
        ]),
    )?;
    let lock = Lock::new(Sha256::of(POLICY.as_bytes()), spec::DigestMap::default());
    fs::write(root.join(Spec::FILE), POLICY)?;
    fs::write(root.join(Lock::FILE), lock.to_string())?;
    for existing in [false, true] {
        let run = begin(&project)?;
        let groups = &run.stages[0].assignments;
        let writer = claim(&project, &groups[0].id, "writer")?;
        let work = checkout(&writer)?;
        if !existing {
            let note = json!({"id":"records","template":"note","location":".","files":["a.txt"],
                "body":"# Records\n\nOne line per record.\n"});
            docs::save(work, serde_json::from_value(note)?)?;
        }
        let saved = docs::read(work, Some("records"), None, None, None)?;
        let before = if existing { saved["words"].clone() } else { json!(0) };
        let mut report = submit(&writer);
        let revisions = json!({"documents":[{
            "id":"records","revision":saved["revision"],"before":before,"after":saved["words"],
            "disposition":"reviewed","usage":[],"checks":["Checked a.txt."]
        }],"blocked":[]});
        report.outputs = [("revisions".into(), revisions)].into();
        report.execute(&project)?;
        let policy = claim(&project, &groups[1].id, "architect")?;
        let mut proposal = submit(&policy);
        proposal.outputs = [
            ("specification".into(), json!({"text":POLICY})),
            ("coverage".into(), json!("The policy covers the changed file.")),
        ]
        .into();
        proposal.execute(&project)?;
        let lead = claim(&project, &groups[2].id, "editor")?;
        assert_eq!(lead.workspace.worktree.is_none(), existing);
        let reviews = json!({"notes":"Current.","policy":"Unchanged."});
        let finished = summary(&lead.assignment, &reviews)?.execute(&project)?;
        let last = &finished.stages[1];
        assert_eq!(last.status, "unchanged");
        assert!(last.assignments.is_empty());
        assert_eq!(last.snapshot, finished.stages[0].snapshot);
        if existing {
            assert_eq!(finished.header.status, "complete");
            assert!(finished.header.ended_at.is_some());
        } else {
            assert_eq!(finished.header.status, "review");
            assert!(finished.header.ended_at.is_none());
            docs::Markdown::read(root, "records").unwrap_err();
            let snapshot = last.snapshot.clone().context("missing final snapshot")?;
            let applied = Apply { run: run.header.id, snapshot }.execute(&project)?;
            assert_eq!(applied.header.status, "applied");
            assert!(docs::Markdown::read(root, "records")?.body.contains("One line"));
        }
    }
    Ok(())
}
