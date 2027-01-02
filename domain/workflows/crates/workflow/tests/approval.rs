//! Exercise the published proposal, owner decision, installation and integrated checkout together.
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
use serde_json::{Value, json};
use spec::{Lock, Spec, Stored as _};
use std::{fs, path::Path, process::Command};
use store::docs;
use workflow::{Apply, Approve, Brief, Claim, Consolidate, Handoff, Project, Run, Start, Submit};

const GOAL: &str = "# Goal

## Business case
Two desks can sell the same seat.

## Essential now
Sell each seat once.

## Exclusions
Online checkout.

## Economics
The venue pays for the pilot.

## Growth
Add a venue after the pilot.

## Vision
Share one seat ledger.
";
const CASE: &str = "# Reserve a seat

## What
A clerk can reserve the last seat.

## How
Confirm the first request. Refuse the next.

## Why
Two people cannot occupy one seat.
";
const SPEC: &str = "layer \"core\" \"src\" { describe std \"Box office\" }\n";

fn save(dir: &Path, id: &str, body: &str, revision: Option<&str>) -> Result<String> {
    let template = match id {
        "goal" => "goal",
        "desk/guide" => "process",
        _ => "use-case",
    };
    let input = json!({"id":id,"template":template,"body":body,"revision":revision});
    let result = docs::save(dir, serde_json::from_value(input)?)?;
    Ok(serde_json::to_value(result)?["revision"].as_str().context("missing revision")?.into())
}

fn claim(project: &Project, run: &Run, slot: usize) -> Result<Brief> {
    let stage = run.stages.iter().find(|s| s.status == "active").context("missing stage")?;
    let item = &stage.assignments[slot];
    Claim { assignment: item.id.clone(), agent: item.name.clone(), select: None }.execute(project)
}

fn checkout(brief: &Brief) -> Result<&Path> {
    Ok(Path::new(brief.workspace.worktree.as_deref().context("missing checkout")?))
}

fn review(brief: &Brief) -> Consolidate {
    Consolidate {
        assignment: brief.assignment.clone(),
        reviews: [
            ("desk".into(), "Checked reservations at both desks.".into()),
            ("policy".into(), "Checked the approved lock.".into()),
        ]
        .into(),
        handoff: Handoff {
            decision: "Use one ledger.".into(),
            action: "Checked the last seat.".into(),
            next: "Verify the seat allocation.".into(),
        },
    }
}

fn submit(brief: &Brief, outputs: Value) -> Result<Submit> {
    Ok(Submit {
        assignment: brief.assignment.clone(),
        position: brief.current.position,
        outputs: serde_json::from_value(outputs)?,
        omitted: std::collections::BTreeMap::new(),
        blocked: None,
    })
}

fn repository(root: &Path) -> Result<Project> {
    ensure!(Command::new("git").current_dir(root).args(["init", "-q"]).status()?.success());
    Project::init(root)?;
    let project = Project::open(root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/desk.rs"), "pub fn reserve() {}\n")?;
    Ok(project)
}

fn one_writer() -> Value {
    json!([{"name":"desk","objective":"Install approved files.",
        "tasks":["change/goal","change/specification"]}])
}

fn project(root: &Path, publish: &Value, writers: &Value) -> Result<Project> {
    let project = repository(root)?;
    let definition = json!({"id":"seating","description":"Review the last seat.","stages":[
        {"name":"draft","groups":[{"name":"desk","objective":"Draft the complete decision.",
            "tasks":["design/goal","design/specification"],"publish":publish,"context":"report"}]},
        {"name":"owner","groups":[{"name":"desk","objective":"Review all proposed changes.",
            "tasks":["design/approval"],"context":"report"}]},
        {"name":"save","groups":writers}
    ]});
    project.library().save(&serde_json::from_value(definition)?)?;
    Ok(project)
}

fn draft_goal(draft: &Brief) -> Result<Submit> {
    let case = json!({"id":"desk/seat","title":"Reserve a seat",
        "what":"A clerk can reserve the last seat.",
        "how":"Confirm the first request. Refuse the next.",
        "why":"Two people cannot occupy one seat."});
    submit(draft, json!({"goal":GOAL,"drafts":{"cases":[case]}}))
}

fn start(project: &Project, policy: &Value) -> Result<Run> {
    let run = Start {
        name: "seating".into(),
        request: "Prevent double bookings.".into(),
        mode: None,
        previous_run: None,
    }
    .execute(project)?;
    let draft = claim(project, &run, 0)?;
    let drafting = draft_goal(&draft)?.execute(project)?;
    assert_eq!(drafting.stages[0].assignments.len(), 1);
    assert_eq!(drafting.stages[0].status, "active");
    assert_eq!(drafting.stages[1].status, "queued");
    let policy_task = project.brief(&draft.assignment)?;
    let ready = submit(
        &policy_task,
        json!({"specification":policy,"coverage":"The existing rules cover this layer."}),
    )?
    .execute(project)?;
    approve(project, &ready)
}

fn approve(project: &Project, ready: &Run) -> Result<Run> {
    assert_eq!(ready.stages[0].status, "complete");
    assert_eq!(ready.stages[1].assignments.len(), 1);
    let owner = claim(project, ready, 0)?;
    assert!(owner.inputs.contains_key("draft.desk.design/specification.specification"));
    assert!(!owner.inputs.keys().any(|key| key.ends_with(".reviews") || key.ends_with(".handoff")));
    let digest = owner.current.approval.context("missing owner digest")?;
    let install = Approve { assignment: owner.assignment, digest }.execute(project)?;
    assert_eq!(install.stages[1].status, "complete");
    assert_eq!(install.stages[2].status, "active");
    Ok(install)
}

fn documents(brief: &Brief, goal: &str, case: &str) -> Result<Submit> {
    submit(
        brief,
        json!({"goal":"goal","revisions":{"revision":goal,"evidence":[],"pending":[],
        "cases":[{"id":"desk/seat","revision":case}]}}),
    )
}

fn policy(brief: &Brief) -> Result<Submit> {
    submit(brief, json!({"checks":"Checked the core rules, lock digest and module list."}))
}

fn install_documents(project: &Project, brief: &Brief, old: &str) -> Result<()> {
    let dir = checkout(brief)?;
    let changed = format!("{CASE}\nEnable online checkout.\n");
    let correct = save(dir, "desk/seat", CASE, None)?;
    // The Goal is still the untouched baseline. Its real revision alone cannot authorize it.
    ensure!(documents(brief, old, &correct)?.execute(project).is_err());
    let goal = save(dir, "goal", GOAL, Some(old))?;
    let extra = save(dir, "desk/seat", &changed, Some(&correct))?;
    ensure!(documents(brief, &goal, &extra)?.execute(project).is_err());
    let case = save(dir, "desk/seat", CASE, Some(&extra))?;
    ensure!(documents(brief, &goal, &extra)?.execute(project).is_err());
    ensure!(documents(brief, old, &case)?.execute(project).is_err());
    let mut missing = documents(brief, &goal, &case)?;
    missing.outputs.get_mut("revisions").context("revisions")?["cases"] = json!([]);
    ensure!(missing.execute(project).is_err());
    documents(brief, &goal, &case)?.execute(project)?;
    Ok(())
}

#[test]
fn the_owner_approves_complete_documents_and_a_lock_only_revision() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let writers = json!([
        {"name":"desk","objective":"Save the Goal and use cases.","tasks":["change/goal"]},
        {"name":"policy","objective":"Install the approved lock.","tasks":["change/specification"]}
    ]);
    let project = project(root, &Value::Null, &writers)?;
    let old = save(root, "goal", &GOAL.replace("once.", "twice."), None)?;
    let pins = Lock::new(Sha256::of(SPEC.as_bytes()), spec::DigestMap::default()).to_string();
    fs::write(root.join(Spec::FILE), SPEC)?;
    fs::write(root.join(Lock::FILE), format!("# Old lock\n{pins}"))?;
    let run = start(&project, &json!({"text":SPEC,"lock":pins}))?;
    let writer = claim(&project, &run, 0)?;
    install_documents(&project, &writer, &old)?;
    let installer = claim(&project, &run, 1)?;
    let dir = checkout(&installer)?;
    let mut input = policy(&installer)?;
    input.omitted.insert("specification".into(), "Already current.".into());
    input.execute(&project).unwrap_err();
    input.omitted.clear();
    fs::write(dir.join(Lock::FILE), format!("# Different lock\n{pins}"))?;
    input.execute(&project).unwrap_err();
    fs::write(dir.join(Lock::FILE), &pins)?;
    fs::write(dir.join("extra.txt"), "unrelated")?;
    input.execute(&project).unwrap_err();
    fs::remove_file(dir.join("extra.txt"))?;
    input.execute(&project)?;
    let coordinator = claim(&project, &run, 2)?;
    let combined = checkout(&coordinator)?;
    let path = combined.join(".stopslop/documents/desk/seat.md");
    let saved = fs::read_to_string(&path)?;
    fs::write(&path, format!("{saved}\nEnable online checkout.\n"))?;
    review(&coordinator).execute(&project).unwrap_err();
    fs::write(path, saved)?;
    fs::write(combined.join(Lock::FILE), format!("# Other pins\n{pins}"))?;
    review(&coordinator).execute(&project).unwrap_err();
    fs::write(combined.join(Lock::FILE), pins)?;
    let ready = review(&coordinator).execute(&project)?;
    assert_eq!(ready.header.status, "review");
    apply_approved(&project, root, &ready)
}

fn apply_approved(project: &Project, root: &Path, ready: &Run) -> Result<()> {
    let snapshot =
        ready.stages.last().and_then(|stage| stage.snapshot.clone()).context("no snapshot")?;
    let apply = Apply { run: ready.header.id, snapshot };
    let spec = root.join(Spec::FILE);
    let goal = root.join(docs::path("goal"));
    let original = fs::read_to_string(&goal)?;
    // The reviewed patch changes only the lock. A local spec edit must invalidate that pair.
    fs::write(&spec, format!("{SPEC}\n"))?;
    let error = apply.execute(project).err().context("applied a lock to another spec")?;
    ensure!(error.to_string().contains(Spec::FILE), "{error:#}");
    assert_eq!(fs::read_to_string(&goal)?, original);
    fs::write(&spec, SPEC)?;
    // An independent edit elsewhere in the Goal would merge cleanly but was never approved.
    fs::write(&goal, original.replace("one seat ledger", "several ledgers"))?;
    let error = apply.execute(project).err().context("applied an unapproved Goal")?;
    ensure!(error.to_string().contains("goal"), "{error:#}");
    assert!(!root.join(docs::path("desk/seat")).exists());
    fs::write(&goal, original)?;
    assert_eq!(apply.execute(project)?.header.status, "applied");
    assert_eq!(docs::Markdown::read(root, "goal")?.body, GOAL);
    Ok(())
}

#[test]
fn a_hidden_draft_cannot_inherit_consent_even_when_the_files_match() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let publish = json!(["design/goal.goal", "design/specification.specification"]);
    let project = project(tmp.path(), &publish, &one_writer())?;
    let goal = save(tmp.path(), "goal", GOAL, None)?;
    let case = save(tmp.path(), "desk/seat", CASE, None)?;
    let run = start(&project, &json!({"text":SPEC}))?;
    let writer = claim(&project, &run, 0)?;
    let error = documents(&writer, &goal, &case)?.execute(&project).unwrap_err();
    ensure!(error.to_string().contains("drafts"), "{error:#}");
    Ok(())
}

#[test]
fn matching_revisions_need_no_rewrite_or_lock_refresh() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let project = project(root, &Value::Null, &one_writer())?;
    let goal = save(root, "goal", GOAL, None)?;
    let case = save(root, "desk/seat", CASE, None)?;
    let lock = Lock::new(Sha256::of(SPEC.as_bytes()), spec::DigestMap::default());
    let pins = format!("# Kept from the original review\n{lock}");
    fs::write(root.join(Spec::FILE), SPEC)?;
    fs::write(root.join(Lock::FILE), &pins)?;
    let run = start(&project, &json!({"text":SPEC}))?;
    let writer = claim(&project, &run, 0)?;
    let current = json!({"id":"desk/seat","revision":case});
    let stale = json!({"id":"desk/seat","revision":"stale"});
    for (rows, reason) in [
        (json!([current, stale]), "unapproved or duplicate use case desk/seat"),
        (json!([stale, current]), "check the full approved text and revision of desk/seat"),
    ] {
        let mut repeated = documents(&writer, &goal, &case)?;
        repeated.outputs.get_mut("revisions").context("revisions")?["cases"] = rows;
        let error = error::Error::from(repeated.execute(&project).unwrap_err());
        assert_eq!(error.kind, error::Kind::FailedPrecondition);
        assert_eq!(error.message, reason);
        let pending = project.status(Some(run.header.id))?;
        let attempts = &pending.stages[2].assignments[0].tasks[0].attempts;
        let rejected = attempts.last().context("missing rejection")?;
        assert_eq!(rejected.verdict, "rejected");
        assert_eq!(rejected.verification["reason"], reason);
        assert!(rejected.outputs.is_empty());
    }
    let accepted = documents(&writer, &goal, &case)?.execute(&project)?;
    let history = &accepted.stages[2].assignments[0].tasks[0].attempts;
    assert_eq!(history.len(), 3);
    assert_eq!(history[2].verdict, "passed");
    let mut input = policy(&project.brief(&writer.assignment)?)?;
    let dir = checkout(&writer)?;
    fs::write(dir.join(Lock::FILE), lock.to_string())?;
    input.execute(&project).unwrap_err();
    fs::write(dir.join(Lock::FILE), &pins)?;
    input.execute(&project).unwrap_err();
    input.omitted.insert("specification".into(), "Both files match the baseline.".into());
    let complete = input.execute(&project)?;
    assert_eq!(complete.stages[2].assignments.len(), 1);
    assert_eq!(complete.stages[2].snapshot.as_ref(), Some(&complete.baseline));
    assert_eq!(complete.header.status, "complete");
    assert_eq!(fs::read_to_string(root.join(Lock::FILE))?, pins);
    Ok(())
}

#[test]
fn setup_and_guidance_cannot_bypass_the_approved_proposal() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let project = repository(tmp.path())?;
    for (task, name, summary, proposal) in [
        ("change/setup", "setup", "readiness", "specification"),
        ("change/instructions", "guidance", "decisions", "goal"),
    ] {
        let flow = json!({"id":"direct","description":"Prepare the desk.","stages":[
            {"name":"save","groups":[{"name":"desk","objective":"Install.","tasks":[task]}]}
        ]});
        project.library().save(&serde_json::from_value(flow)?)?;
        let run = Start {
            name: "direct".into(),
            request: "Set up the desk.".into(),
            mode: None,
            previous_run: None,
        }
        .execute(&project)?;
        let brief = claim(&project, &run, 0)?;
        let mut input = submit(&brief, json!({ (summary):"No changes needed." }))?;
        input.omitted.insert(name.into(), "Already up to date.".into());
        let error = input.execute(&project).unwrap_err();
        assert!(
            format!("{error:#}").contains(&format!("missing proposed {proposal}")),
            "{error:#}"
        );
        let pending = project.status(Some(run.header.id))?;
        let attempts = &pending.stages[0].assignments[0].tasks[0].attempts;
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0].verdict, "rejected");
        assert!(attempts[0].outputs.is_empty());
        workflow::cancel(&project, run.header.id)?;
        assert!(!checkout(&brief)?.exists());
    }
    Ok(())
}

#[test]
fn approving_the_goal_does_not_authorize_unseen_or_rewritten_guidance() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let project = repository(tmp.path())?;
    let guide = "# Reservations\n\n## Steps\nReserve once.\n\n## Checks\nVerify the seat number.\n";
    for visible in [false, true] {
        let mut publish = vec!["design/goal.goal", "design/goal.drafts"];
        if visible {
            publish.push("design/priorities.guidance");
        }
        let flow = json!({"id":"rules","description":"Update the reservation guide.","stages":[
            {"name":"draft","groups":[{"name":"desk","objective":"Draft the guide.",
                "tasks":["design/priorities","design/goal"],"publish":publish,"context":"report"}]},
            {"name":"owner","groups":[{"name":"owner","objective":"Review the drafts.",
                "tasks":["design/approval"],"context":"report"}]},
            {"name":"save","groups":[{"name":"desk","objective":"Save only approved guidance.",
                "tasks":["change/instructions"]}]}
        ]});
        project.library().save(&serde_json::from_value(flow)?)?;
        let run = Start {
            name: "rules".into(),
            request: "Clarify reservations.".into(),
            mode: None,
            previous_run: None,
        }
        .execute(&project)?;
        let plan = claim(&project, &run, 0)?;
        submit(
            &plan,
            json!({"decisions":"Keep offline sales.",
            "guidance":{"id":"desk/guide","text":guide}}),
        )?
        .execute(&project)?;
        let owner = draft_goal(&project.brief(&plan.assignment)?)?.execute(&project)?;
        let consent = claim(&project, &owner, 0)?;
        let digest = consent.current.approval.context("missing approval digest")?;
        let ready = Approve { assignment: consent.assignment, digest }.execute(&project)?;
        let writer = claim(&project, &ready, 0)?;
        let dir = checkout(&writer)?;
        let revision = save(dir, "desk/guide", &guide.replace("once", "twice"), None)?;
        let edits = submit(&writer, json!({"guidance":"desk/guide","decisions":"One seat."}))?;
        let failed = edits.execute(&project).unwrap_err();
        let reason = if visible { "exact approved guidance" } else { "publish guidance" };
        assert!(format!("{failed:#}").contains(reason), "{failed:#}");
        if visible {
            save(dir, "desk/guide", guide, Some(&revision))?;
            let reviewed = edits.execute(&project)?;
            let snapshot = reviewed.stages[2].snapshot.clone().context("missing guide snapshot")?;
            assert!(!tmp.path().join(docs::path("desk/guide")).exists());
            Apply { run: reviewed.header.id, snapshot }.execute(&project)?;
            assert_eq!(docs::Markdown::read(tmp.path(), "desk/guide")?.body, guide);
        } else {
            fs::remove_file(dir.join(docs::path("desk/guide")))?;
            workflow::cancel(&project, run.header.id)?;
        }
    }
    Ok(())
}

fn report_task(project: &Project, name: &str, task: &str) -> Result<Run> {
    let flow = json!({"id":name,"description":"Review the reservation desk.","stages":[
        {"name":"review","groups":[{"name":"desk","objective":"Check the desk policy.",
             "tasks":[task]}]}
    ]});
    project.library().save(&serde_json::from_value(flow)?)?;
    Start {
        name: name.into(),
        request: "Review the current desk.".into(),
        mode: None,
        previous_run: None,
    }
    .execute(project)
}

#[test]
fn the_checker_records_baseline_evidence_and_blocks_new_findings_despite_a_clean_claim()
-> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let project = repository(root)?;
    let policy = SPEC.replace("layer ", "layer    ");
    let formatted = spec::format(&policy)?;
    assert_ne!(formatted, policy);
    let write = |text: &str| -> Result<()> {
        let pins = Lock::new(Sha256::of(text.as_bytes()), spec::DigestMap::default());
        fs::write(root.join(Spec::FILE), text)?;
        fs::write(root.join(Lock::FILE), pins.to_string())?;
        Ok(())
    };
    write(&policy)?;
    let deliver = |name: &str| -> Result<Run> {
        let run = report_task(&project, name, "evaluate/compliance")?;
        let brief = claim(&project, &run, 0)?;
        submit(&brief, json!({"enforcement":"All checks passed."}))?.execute(&project)
    };
    let failed = deliver("desk").unwrap_err();
    assert!(format!("{failed:#}").contains("stopslop fmt"), "{failed:#}");
    let adopted = deliver("start_existing")?;
    let result = &adopted.stages[0].assignments[0].tasks[0].attempts[0];
    assert_eq!(result.outputs[0].kind, "text");
    let check = &result.verification["checks"][0];
    assert_eq!(check["clean"], false);
    assert_eq!(check["findings"], 1);
    assert_eq!(check["baseline"][0]["rule"], "spec");
    assert_eq!(check["baseline"][0]["path"], Spec::FILE);
    assert!(check["baseline"][0]["message"].as_str().is_some_and(|s| s.contains("stopslop fmt")));
    write(&formatted)?;
    let clean = deliver("desk")?;
    let check = &clean.stages[0].assignments[0].tasks[0].attempts[0].verification["checks"][0];
    assert_eq!(check["findings"], 0);
    assert_eq!(check["clean"], true);

    // Reusing the name on a custom record must not activate the old six-field report.
    let mut local = project
        .library()
        .catalog()?
        .tasks
        .into_iter()
        .find(|t| t.id == "evaluate/compliance")
        .context("compliance task")?;
    local.id = "check/receipts".into();
    local.outputs.insert("enforcement".into(), serde_json::from_value(json!({
        "type":"data","description":"How many cases ran?", "verify":["architecture"],
        "schema":{"type":"object","required":["count"],"properties":{"count":{"type":"integer"}}}
    }))?);
    project.library().save(&workflow::Definition::Task(local))?;
    let run = report_task(&project, "receipts", "check/receipts")?;
    let brief = claim(&project, &run, 0)?;
    let checked = submit(&brief, json!({"enforcement":{"count":2}}))?.execute(&project)?;
    let result = &checked.stages[0].assignments[0].tasks[0].attempts[0];
    assert_eq!(result.verification["checks"][0]["clean"], true);
    Ok(())
}

fn propose_policy(project: &Project) -> Result<Run> {
    let run = Start {
        name: "boundary".into(),
        request: "Keep both desks in the same layer.".into(),
        mode: None,
        previous_run: None,
    }
    .execute(project)?;
    let draft = claim(project, &run, 0)?;
    let outputs =
        json!({"specification":{"text":SPEC},"coverage":"The existing rules cover this layer."});
    submit(&draft, outputs)?.execute(project)
}

fn install_policy(project: &Project) -> Result<()> {
    let run = propose_policy(project)?;
    let assignment = run.stages[1].assignments[0].id.clone();
    let stale = Approve { assignment, digest: "stale".into() }
        .execute(project)
        .err()
        .context("stale policy digest accepted")?;
    assert_eq!(error::Error::from(stale).kind, error::Kind::Aborted);
    let pending = project.status(Some(run.header.id))?;
    assert_eq!(pending.stages[1].status, "active");
    assert!(pending.stages[1].assignments[0].tasks[0].attempts.is_empty());
    assert_eq!(pending.stages[2].status, "queued");
    let install = approve(project, &run)?;
    let writer = claim(project, &install, 0)?;
    let dir = checkout(&writer)?;
    let input = policy(&writer)?;
    fs::write(dir.join(Spec::FILE), SPEC)?;
    let err = input.execute(project).err().context("admitted policy without its lock")?;
    assert_eq!(error::Error::from(err).kind, error::Kind::FailedPrecondition);
    let lock = Lock::new(Sha256::of(SPEC.as_bytes()), spec::DigestMap::default());
    fs::write(dir.join(Lock::FILE), lock.to_string())?;
    let ready = input.execute(project)?;
    assert_eq!(ready.header.status, "review");
    assert_eq!(ready.stages[2].assignments.len(), 1);
    let snapshot = ready.stages[2].snapshot.clone().context("missing policy snapshot")?;
    Apply { run: ready.header.id, snapshot }.execute(project)?;
    Ok(())
}

#[test]
fn a_repeat_policy_proposal_skips_only_the_decision_and_still_verifies_both_files() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let project = repository(tmp.path())?;
    let definition = json!({"id":"boundary","description":"Check the desk policy.","stages":[
        {"name":"draft","groups":[{"name":"desk","objective":"Draft the boundary.",
            "tasks":["design/specification"],"context":"report"}]},
        {"name":"owner","when":"policy_changed","groups":[{"name":"desk",
            "objective":"Review changes.","tasks":["design/approval"],"context":"report"}]},
        {"name":"save","groups":[{"name":"desk","objective":"Verify the approved boundary.",
            "tasks":["change/specification"]}]}
    ]});
    project.library().save(&serde_json::from_value(definition)?)?;
    // A project may choose the name of the one approval output.
    let mut approval =
        project.library().catalog()?.inspect(Some("task"), Some("design/approval"))?;
    let fields = approval["outputs"].as_object_mut().context("missing approval definition")?;
    let output = fields.remove("consent").context("missing approval")?;
    fields.insert("accepted".into(), output);
    project.library().save(&serde_json::from_value(approval)?)?;
    install_policy(&project)?;
    let repeat = propose_policy(&project)?;
    assert_eq!(repeat.stages[1].status, "unchanged");
    assert!(repeat.stages[1].assignments.is_empty());
    assert_eq!(repeat.stages[1].snapshot, repeat.stages[0].snapshot);
    assert_eq!(repeat.stages[2].status, "active");
    let writer = claim(&project, &repeat, 0)?;
    let dir = checkout(&writer)?;
    let pins = fs::read_to_string(dir.join(Lock::FILE))?;
    let mut input = policy(&writer)?;
    let other = SPEC.replace("Box office", "Another policy");
    let lock = Lock::new(Sha256::of(other.as_bytes()), spec::DigestMap::default());
    fs::write(dir.join(Spec::FILE), other)?;
    fs::write(dir.join(Lock::FILE), lock.to_string())?;
    input.execute(&project).unwrap_err();
    fs::write(dir.join(Spec::FILE), SPEC)?;
    input.execute(&project).unwrap_err();
    fs::write(dir.join(Lock::FILE), pins)?;
    input.omitted.insert("specification".into(), "Both files match the existing policy.".into());
    let complete = input.execute(&project)?;
    assert_eq!(complete.header.status, "complete");
    Ok(())
}
