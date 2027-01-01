//! Follow a policy proposal from a delegate checkout through owner approval and application.
use super::{
    STOPSLOP,
    http::Api,
    workflow::{cli, direct_snapshot, invoke},
};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use spec::{Lock, Spec, Stored as _};
use std::{fs, path::Path, process::Command, sync::Barrier, thread};

const SPEC: &str = "layer \"core\" \"src\" { describe std \"Library\" }\n";

/// A matching legacy digest can cover a spec that fails today's declaration checks.
#[test]
fn rejects_incomplete_relock() -> Result<()> {
    let project = super::repository("relock")?;
    let root = project.path();
    fs::create_dir(root.join(".stopslop"))?;
    let original = "   undeclared   \r\n";
    let digest = "f8ce5527f4c17d1aa1160f11e5a249f6108b02333c7d200d9b30f1c027df1ee5";
    let lock = format!("spec = \"{digest}\"\n");
    fs::write(root.join(Spec::FILE), original)?;
    fs::write(root.join(Lock::FILE), &lock)?;
    let cache = download::Cache::locate()?;
    let approved = arch::Arch::open(root, &cache)?.locked()??;
    let mut commands = vec![vec!["fmt"]];
    if arch::catalog::Catalog::own()?.is_some() {
        commands.push(vec!["add", "uses"]);
    }
    for args in commands {
        let output = Command::new(STOPSLOP).arg("-C").arg(root).args(args).output()?;
        assert_eq!(output.status.code(), Some(2));
        let error = String::from_utf8(output.stderr)?;
        ensure!(error.contains("stopslop add undeclared"), "{error}");
        assert_eq!(fs::read_to_string(root.join(Spec::FILE))?, original);
        assert_eq!(fs::read_to_string(root.join(Lock::FILE))?, lock);
        assert_eq!(arch::Arch::open(root, &cache)?.locked()??, approved);
        assert!(!root.join(".stopslop/local/stopslop.db").exists());
    }
    Ok(())
}

#[test]
fn architecture_tracks_setup_without_creating_a_database_or_runs() -> Result<()> {
    let directory = super::repository("setup-read")?;
    let root = directory.path();
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let setup = || -> Result<Value> {
        Ok(api.ask("GET", "architecture", &Value::Null, 200)?["setup"].clone())
    };
    assert_eq!(setup()?, json!({"action":"start"}));
    assert!(root.join(".stopslop/local/ui.json").is_file());
    assert!(!root.join(".stopslop/local/stopslop.db").exists());
    workflow::Project::init(root)?;
    assert_eq!(setup()?, json!({"action":"start"}));
    let project = workflow::Project::open(root)?;
    assert!(project.runs()?.is_empty());
    let start = json!({"name":"start_new","request":"Start with invoices","mode":"plan"});
    let run = api.ask("POST", "runs", &start, 200)?;
    let id = run["id"].as_i64().context("missing setup run")?;
    api.ask("POST", "runs", &json!({"name":"refactor","request":"Review"}), 200)?;
    assert_eq!(setup()?, json!({"action":"resume","run":id}));
    assert_eq!(project.runs()?.len(), 2);
    let resumed = restart_blocked_setup(&api, &run, id)?;
    assert_eq!(setup()?, json!({"action":"resume","run":resumed}));
    let cancelled = api.ask("DELETE", &format!("runs/{resumed}"), &Value::Null, 200)?;
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(setup()?, json!({"action":"start"}));
    Ok(())
}

#[test]
fn the_ui_shows_the_markdown_received_on_claim_and_in_the_delegate_session() -> Result<()> {
    let directory = super::repository("assignment-instructions")?;
    let root = directory.path().canonicalize()?;
    workflow::Project::init(&root)?;
    let server = super::http::Server::start(&root)?;
    let api = server.api();
    check_markdown(&root, &api, "start_new", false)?;
    check_markdown(&root, &api, "refactor", true)
}

fn check_markdown(root: &Path, api: &Api<'_>, workflow: &str, includes_prompt: bool) -> Result<()> {
    let start = json!({"name":workflow,"request":"Start with invoices","mode":"plan"});
    let run = api.ask("POST", "runs", &start, 200)?;
    let group = &run["stages"][0]["assignments"][0];
    let id = group["id"].as_str().context("missing assignment")?;
    let route = format!("assignments/{id}/instructions");
    let before = api.ask("GET", &route, &Value::Null, 200)?;
    let current = api.ask("GET", &format!("runs/{}", run["id"]), &Value::Null, 200)?;
    assert_eq!(current["stages"][0]["assignments"][0], *group);

    let tools = toolbox::Toolbox::new(Some(root.to_owned()), download::Cache::locate()?);
    let args = json!({"assignment":id, "agent":"interviewer"});
    let claim = tools.call("workflow_claim", args.as_object().context("claim")?.clone())?;
    let claimed = toolbox::reply::instructions(&claim);
    let shown = api.ask("GET", &route, &Value::Null, 200)?;
    assert_eq!(shown["markdown"], claimed);
    assert_eq!(shown["task"], before["task"]);
    assert_eq!(shown["position"], 1);
    assert!(claimed.starts_with("# ") && claimed.contains("## Steps"));
    assert_eq!(claimed.contains("Start with invoices"), includes_prompt);
    assert!(claimed.contains("workflow_submit"));
    assert!(!claimed.contains("additionalProperties") && !claimed.contains("trusted harness"));

    let agent = toolbox::Toolbox::assigned(root, download::Cache::locate()?, id.to_owned())?;
    let refreshed = agent.call("workflow_brief", serde_json::Map::new())?;
    assert_eq!(claimed, toolbox::reply::instructions(&refreshed));

    let run_path = format!("runs/{}", run["id"]);
    api.ask("DELETE", &run_path, &Value::Null, 200)?;
    let stage = run["stages"][0]["name"].as_str().context("missing stage")?;
    let saved = api.ask("GET", &format!("{run_path}/previews/{stage}"), &Value::Null, 200)?;
    assert_eq!(saved["assignments"][0]["markdown"], claimed);
    Ok(())
}

fn restart_blocked_setup(api: &Api<'_>, run: &Value, id: i64) -> Result<i64> {
    let restart = json!({"name":"start_new","request":"Start with refunds","previous_run":id});
    api.ask("POST", "runs", &restart, 422)?;
    let interview = claim(api, run, 0)?;
    let group = interview["assignment"].as_str().context("interview")?;
    let block = json!({"assignment":group,"position":1,"blocked":"Scope changed"});
    api.ask("POST", &format!("assignments/{group}/submissions"), &block, 200)?;
    let next = api.ask("POST", "runs", &restart, 200)?;
    assert_eq!(next["previous_run"], id);
    assert_eq!(next["mode"], "plan");
    assert_eq!(next["stages"][0]["assignments"][0]["tasks"][0]["attempts"], json!([]));
    let prior = api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?;
    assert_eq!(prior["status"], "superseded");
    let attempts = &prior["stages"][0]["assignments"][0]["tasks"][0]["attempts"];
    assert_eq!(attempts[0]["verdict"], "blocked");
    next["id"].as_i64().context("restarted run")
}

fn claim(api: &Api<'_>, run: &Value, stage: usize) -> Result<Value> {
    let group = &run["stages"][stage]["assignments"][0];
    let id = group["id"].as_str().context("missing assignment")?;
    let body = json!({"assignment":id,"agent":group["name"]});
    let brief = api.ask("POST", &format!("assignments/{id}/claims"), &body, 200)?;
    assert_eq!(api.ask("GET", &format!("assignments/{id}/brief"), &Value::Null, 200)?, brief);
    Ok(brief)
}

fn policy_project(name: &str) -> Result<tempfile::TempDir> {
    let project = super::repository(name)?;
    let root = project.path();
    workflow::Project::init(root)?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "pub fn charge() {}\n")?;
    Ok(project)
}

fn review_policy(api: &Api<'_>, root: &Path, spec: &str) -> Result<Value> {
    let draft = proposal(api, spec)?;
    let approved = approval(api, &draft, spec)?;
    install(api, &approved, root, spec)
}

fn proposal(api: &Api<'_>, spec: &str) -> Result<Value> {
    let flow = json!({"id":"policy","description":"Review and lock the library boundary","stages":[
        {"name":"draft","groups":[{"name":"architect","objective":"Draft the policy",
            "context":"report","tasks":["design/specification"]}]},
        {"name":"review","groups":[{"name":"owner","objective":"Review the boundary",
            "context":"report","tasks":["design/approval"]}]},
        {"name":"install","groups":[{"name":"writer","objective":"Lock the agreed boundary",
            "scope":[Spec::FILE,Lock::FILE],"tasks":["change/specification"]}]}
    ]});
    api.ask("PUT", "catalog/workflow/policy", &flow, 200)?;
    let start = json!({"name":"policy","request":"Keep src in the library"});
    let run = api.ask("POST", "runs", &start, 200)?;
    let draft = claim(api, &run, 0)?;
    let id = draft["assignment"].as_str().context("architect")?;
    let body = json!({"assignment":id,"position":1,"outputs":{
        "specification":{"text":spec},"coverage":{"rules":[],"gaps":["No import rule yet"]}}});
    let saved = api.ask("POST", &format!("assignments/{id}/submissions"), &body, 200)?;
    assert_eq!(saved["stages"][1]["baseline"], direct_snapshot(&saved["stages"][0])?);
    assert_eq!(saved["stages"][1]["status"], "active");
    Ok(saved)
}

fn approval(api: &Api<'_>, run: &Value, spec: &str) -> Result<Value> {
    let owner = claim(api, run, 1)?;
    let id = owner["assignment"].as_str().context("owner")?;
    let digest = owner["approval"].as_str().context("digest")?;
    let artifact = &owner["inputs"]["draft.architect.design/specification.specification"];
    assert_eq!(owner["inputs"].as_object().context("draft inputs")?.len(), 2);
    assert!(owner["inputs"]["draft.architect.design/specification.coverage"]["id"].is_i64());
    let output = artifact["id"].as_i64().context("proposal output")?;
    let page =
        api.ask("POST", &format!("outputs/{output}/pages"), &json!({"output":output}), 200)?;
    let text = page["text"].as_str().context("proposal text")?;
    assert_eq!(serde_json::from_str::<Value>(text)?, json!({"text":spec}));
    let forged = json!({"assignment":id,"position":1,"outputs":{"consent":{"digest":digest}}});
    let read = || api.ask("GET", &format!("runs/{}", run["id"]), &Value::Null, 200);
    let before = read()?;
    for path in ["tools/workflow_submit".to_owned(), format!("assignments/{id}/submissions")] {
        assert_eq!(api.ask("POST", &path, &forged, 403)?["kind"], "permission_denied");
    }
    let path = format!("assignments/{id}/approvals");
    let wrong = json!({"assignment":id,"digest":run["baseline"]});
    assert_eq!(api.ask("POST", &path, &wrong, 409)?["kind"], "aborted");
    let consent = json!({"assignment":id,"digest":digest});
    api.foreign_origin().ask("POST", &path, &consent, 403)?;
    assert_eq!(read()?, before);
    let approved = api.ask("POST", &path, &consent, 200)?;
    assert_eq!(approved["stages"][2]["baseline"], direct_snapshot(&approved["stages"][1])?);
    assert_eq!(approved["stages"][2]["status"], "active");
    Ok(approved)
}

fn install(api: &Api<'_>, run: &Value, root: &Path, spec: &str) -> Result<Value> {
    let writer = claim(api, run, 2)?;
    let consent = &run["stages"][1]["assignments"][0]["tasks"][0]["attempts"][0]["outputs"][0];
    assert_eq!(writer["inputs"]["review.owner.design/approval.consent"], *consent);
    assert!(writer["inputs"].get("draft.architect.design/specification.coverage").is_none());
    let checkout = Path::new(writer["worktree"].as_str().context("missing checkout")?);
    assert!(checkout.starts_with(root.canonicalize()?.join(".stopslop/local/worktrees")));
    let id = writer["assignment"].as_str().context("writer")?;
    let path = format!("assignments/{id}/submissions");
    let block = json!({"assignment":id,"position":1,"blocked":"Waiting for lock review"});
    let paused = api.ask("POST", &path, &block, 200)?;
    assert_eq!(paused["stages"][2]["assignments"][0]["status"], "blocked");
    assert_eq!(claim(api, &paused, 2)?["worktree"], writer["worktree"]);
    fs::write(checkout.join(Spec::FILE), spec)?;
    let submit = json!({"assignment":id,"position":1,"outputs":{"checks":{
        "lock":"Policy locked","layers":[{"layer":"core","active":[],"missing":["uses"]}],"ci":[]}}});
    assert_eq!(api.ask("POST", &path, &submit, 422)?["kind"], "failed_precondition");
    let locked = Command::new(STOPSLOP).current_dir(checkout).arg("lock").output()?;
    ensure!(locked.status.success(), "{}", String::from_utf8_lossy(&locked.stderr));
    assert!(checkout.join(Lock::FILE).is_file());
    let reviewed = api.ask("POST", &path, &submit, 200)?;
    assert!(!checkout.exists());
    assert!(!root.join(Spec::FILE).exists());
    Ok(reviewed)
}

#[test]
fn approved_policy_and_lock_apply_together_after_snapshot_review() -> Result<()> {
    let project = policy_project("policy")?;
    let root = project.path();
    let repo = git2::Repository::open(root)?;
    let mut index = repo.index()?;
    index.add_path(Path::new("src/lib.rs"))?;
    index.write()?;
    let staged = index.write_tree()?;
    fs::write(root.join("src/lib.rs"), "pub fn charge(amount: u32) {}\n")?;
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let result = review_policy(&api, root, SPEC)?;
    let command = application(&result)?;
    let id = command.run;
    let diff = json!({"run":id,"summary":true});
    let changes = api.ask("POST", &format!("runs/{id}/diffs"), &diff, 200)?;
    let text = changes["text"].as_str().context("missing changes")?;
    assert!(text.contains(Spec::FILE) && text.contains(Lock::FILE), "{text}");
    assert!(!text.contains("local/") && !text.contains("lib.rs"), "{text}");
    let path = format!("runs/{id}/applications");
    let stale = json!({"run":id,"snapshot":result["baseline"]});
    assert_eq!(api.ask("POST", &path, &stale, 409)?["kind"], "aborted");
    let apply = json!(command);
    api.foreign_origin().ask("POST", &path, &apply, 403)?;
    let rejected = cli(root, &["apply", &id.to_string(), &command.snapshot], None, 2)?;
    assert_eq!(rejected["kind"], "failed_precondition");
    assert!(!root.join(Lock::FILE).exists());
    assert_eq!(api.ask("POST", &path, &apply, 200)?["status"], "applied");
    api.ask("POST", &path, &apply, 422)?;
    assert_eq!(repo.index()?.write_tree()?, staged);
    assert_eq!(fs::read_to_string(root.join("src/lib.rs"))?, "pub fn charge(amount: u32) {}\n");
    let architecture = api.ask("GET", "architecture", &Value::Null, 200)?;
    assert_eq!(architecture["spec"], SPEC);
    assert_eq!(architecture["locked"], true);
    assert!(architecture.get("setup").is_none());
    Ok(())
}

#[test]
fn application_conflict_preserves_both_the_review_and_the_local_edit() -> Result<()> {
    let project = policy_project("policy-conflict")?;
    let root = project.path();
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let result = review_policy(&api, root, SPEC)?;
    let command = application(&result)?;
    let id = command.run;
    let path = format!("runs/{id}/applications");
    fs::write(root.join(Spec::FILE), "// external edit\r\n")?;
    let failure = api.ask("POST", &path, &json!(command), 409);
    assert_eq!(fs::read_to_string(root.join(Spec::FILE))?, "// external edit\r\n");
    assert!(!root.join(Lock::FILE).exists());
    assert_eq!(api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?, result);
    assert_eq!(failure?["kind"], "aborted");
    Ok(())
}

fn application(review: &Value) -> Result<workflow::Apply> {
    assert_eq!(review["status"], "review");
    let run = review["id"].as_i64().context("missing run")?;
    let stages = review["stages"].as_array().context("missing stages")?;
    let snapshot = direct_snapshot(stages.last().context("missing final stage")?)?;
    assert_ne!(review["baseline"], snapshot);
    Ok(workflow::Apply { run, snapshot: snapshot.to_owned() })
}

// Use independent database connections so the UI's request queue cannot serialize the race.
fn race_applications(root: &Path, commands: &[workflow::Apply; 2]) -> Result<(usize, usize)> {
    let first = workflow::Project::open(root)?;
    let second = workflow::Project::open(root)?;
    let start = &Barrier::new(2);
    let results = thread::scope(|scope| {
        let worker = scope.spawn(move || {
            start.wait();
            commands[0].execute(&first)
        });
        start.wait();
        let other = commands[1].execute(&second);
        (worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)), other)
    });
    let (winner, loser, applied, conflict) = match results {
        (Ok(run), Err(error)) => (0, 1, run, error),
        (Err(error), Ok(run)) => (1, 0, run, error),
        (Ok(_), Ok(_)) => anyhow::bail!("both conflicting policies applied"),
        (Err(a), Err(b)) => anyhow::bail!("neither policy applied: {a:#}, {b:#}"),
    };
    assert_eq!(applied.header.id, commands[winner].run);
    assert_eq!(applied.header.status, "applied");
    assert_eq!(error::Error::from(conflict).kind, error::Kind::Aborted);
    Ok((winner, loser))
}

#[test]
fn competing_approved_policies_apply_once_and_preserve_the_other_review() -> Result<()> {
    let directory = policy_project("competing-policies")?;
    let root = directory.path();
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let specs = [SPEC, "layer \"core\" \"src\" { describe std \"Billing library\" }\n"];
    let reviews = [review_policy(&api, root, specs[0])?, review_policy(&api, root, specs[1])?];
    let commands = [application(&reviews[0])?, application(&reviews[1])?];
    assert_ne!(commands[0].snapshot, commands[1].snapshot);
    let swapped = json!({"run":commands[0].run,"snapshot":commands[1].snapshot});
    let path = format!("runs/{}/applications", commands[0].run);
    assert_eq!(api.ask("POST", &path, &swapped, 409)?["kind"], "aborted");
    assert!(!root.join(Spec::FILE).exists());
    assert!(!root.join(Lock::FILE).exists());
    let (winner, loser) = race_applications(root, &commands)?;

    let read = |i: usize| api.ask("GET", &format!("runs/{}", commands[i].run), &Value::Null, 200);
    assert_eq!(read(winner)?["status"], "applied");
    assert_eq!(read(loser)?, reviews[loser]);
    let retry = &commands[loser];
    let path = format!("runs/{}/applications", retry.run);
    assert_eq!(api.ask("POST", &path, &json!(retry), 409)?["kind"], "aborted");
    assert_eq!(read(loser)?, reviews[loser]);
    let architecture = api.ask("GET", "architecture", &Value::Null, 200)?;
    assert_eq!(architecture["spec"], specs[winner]);
    assert_eq!(architecture["locked"], true);
    Ok(())
}

fn export_review(root: &Path) -> Result<super::http::Server> {
    workflow::Project::init(root)?;
    fs::write(root.join("lib.rs"), "pub fn pay() {}\n")?;
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let task = json!({
        "id":"review/exports","description":"Record public API decisions","when":"Before release",
        "instructions":"Write a note and annotate the exported function.","skills":[],
        "done":"- **Deliverable** A decision and a note\n- **Check** Review the public name",
        "example":"- **Input** `lib.rs` exports pay\n- **Action** Review pay\n- **Result** Keep pay",
        "outputs":{
            "decision":{"type":"document","template":"note","description":"API decision"},
            "notes":{"type":"annotations","description":"Function reviews"}
        }
    });
    let flow = json!({"id":"exports","description":"Review the public API","stages":[
        {"name":"review","groups":[{"name":"author","objective":"Document the public API",
            "tasks":["review/exports"]}]}]});
    api.ask("PUT", "catalog/task/review/exports", &task, 200)?;
    api.ask("PUT", "catalog/workflow/exports", &flow, 200)?;
    Ok(server)
}

fn write_reviews(checkout: &Path, run: i64) -> Result<(Value, Value)> {
    let doc = ["save", "exports", "--template=note", "--file=lib.rs"];
    let note = ["save", "--path=lib.rs", "--scope=file", "--group=review/api", "--note=Public API"];
    let body = Some("Keep pay in the library.");
    let wrong = format!("--workflow-id={}", run + 1);
    let writes = [("docs", doc.as_slice(), body), ("annotations", note.as_slice(), None)];
    for (family, args, input) in writes {
        let mut args = args.to_vec();
        args.push(&wrong);
        let refused = invoke(checkout, family, &args, input, 2)?;
        assert_eq!(refused["details"]["fields"][0]["field"], "workflow_id", "{refused}");
    }
    let saved = invoke(checkout, "docs", &doc, body, 0)?;
    let annotated = invoke(checkout, "annotations", &note, None, 0)?;
    assert_eq!(saved["workflow_id"], run);
    assert_eq!(annotated["workflow_id"], run);

    let revision = saved["revision"].as_str().context("missing revision")?;
    let mut edit = doc.to_vec();
    let id = run.to_string();
    edit.extend(["--revision", revision, "--workflow-id", &id]);
    let edited = invoke(checkout, "docs", &edit, Some("Keep pay public for billing."), 0)?;
    assert_eq!(edited["workflow_id"], run);
    Ok((edited, annotated))
}

fn check_review_access(root: &Path, doc: &Value, note: &Value) -> Result<()> {
    let audit = cli(root, &["start", "docs", "Review the public API"], None, 0)?;
    let group = audit["stages"][0]["assignments"][0]["id"].as_str().context("auditor")?;
    let brief = cli(root, &["claim", group, "reader"], None, 0)?;
    let checkout = Path::new(brief["worktree"].as_str().context("reader checkout")?);
    let id = note["id"].to_string();
    let append = ["append", "exports", "--body=Replace pay"];
    let revision = note["revision"].as_str().context("note revision")?;
    let delete = ["delete", &id, "--revision", revision];
    assert_eq!(invoke(checkout, "docs", &append, None, 2)?["kind"], "permission_denied");
    assert_eq!(invoke(checkout, "annotations", &delete, None, 2)?["kind"], "permission_denied");
    assert_eq!(invoke(checkout, "docs", &["read", "exports"], None, 0)?, *doc);
    assert_eq!(invoke(checkout, "annotations", &["read", &id], None, 0)?, *note);
    Ok(())
}

#[test]
fn cli_checkout_writes_survive_submission_application_and_local_removal() -> Result<()> {
    let project = super::repository("cli-review")?;
    let root = project.path();
    let server = export_review(root)?;
    let run = cli(root, &["start", "exports", "Review pay"], None, 0)?;
    let id = run["id"].as_i64().context("missing run")?;
    let author = run["stages"][0]["assignments"][0]["id"].as_str().context("author")?;
    let brief = cli(root, &["claim", author, "writer"], None, 0)?;
    let checkout = Path::new(brief["worktree"].as_str().context("checkout")?);
    let (doc, note) = write_reviews(checkout, id)?;
    let other = super::repository("unrelated")?;
    workflow::Project::init(other.path())?;
    let fake = other.path().join(".stopslop/local/worktrees").join(author);
    git2::Repository::init(&fake)?;
    let save = ["save", "exports", "--template=note"];
    let refused = invoke(&fake, "docs", &save, Some("Unregistered checkout."), 2)?;
    assert_eq!(refused["kind"], "not_found");
    assert!(!fake.join(".stopslop/documents/exports.md").exists());
    let filter = format!("--workflow-id={id}");
    let read = |dir: &Path, family| invoke(dir, family, &["read", &filter], None, 0);
    assert_eq!(read(checkout, "docs")?["documents"][0]["id"], "exports");
    assert_eq!(read(root, "docs")?["documents"], json!([]));
    assert_eq!(read(root, "annotations")?["annotations"], json!([]));

    let submit = json!({"assignment":author,"position":1,
        "outputs":{"decision":"exports","notes":[note["id"]]}});
    let reviewed = cli(root, &["submit"], Some(&submit.to_string()), 0)?;
    assert!(!checkout.exists());
    let apply = json!(application(&reviewed)?);
    server.api().ask("POST", &format!("runs/{id}/applications"), &apply, 200)?;
    drop(server);
    fs::remove_dir_all(root.join(".stopslop/local"))?;
    assert_eq!(cli(root, &["runs"], None, 0)?, json!([]));
    assert_eq!(read(root, "docs")?["documents"][0]["id"], "exports");
    assert_eq!(invoke(root, "docs", &["read", "exports"], None, 0)?, doc);
    assert_eq!(read(root, "annotations")?["annotations"], json!([note]));
    check_review_access(root, &doc, &note)
}

#[test]
fn assigned_reviews_travel_with_the_code_without_local_run_history() -> Result<()> {
    use super::workflow::tool;

    let project = super::repository("review-evidence")?;
    let root = project.path();
    let server = export_review(root)?;
    let api = server.api();
    let request = json!({"name":"exports","request":"Review pay"});
    let run = api.ask("POST", "runs", &request, 200)?;
    let id = run["id"].as_i64().context("missing run")?;
    let brief = claim(&api, &run, 0)?;
    let group = brief["assignment"].as_str().context("author")?;
    let checkout = Path::new(brief["worktree"].as_str().context("checkout")?);
    let doc = json!({"assignment":group,"id":"exports","template":"note",
        "body":"Keep pay in the library.","files":["lib.rs"]});
    let note = json!({"assignment":group,"path":"lib.rs","scope":"file",
        "group":"review/api","note":"Exported for billing."});
    for (name, body) in [("docs_save", &doc), ("annotations_save", &note)] {
        let mut wrong = body.clone();
        wrong["workflow_id"] = json!(id + 1);
        let refused = api.ask("POST", &format!("tools/{name}"), &wrong, 400)?;
        assert_eq!(refused["details"]["fields"][0]["field"], "workflow_id");
    }
    let saved = tool(&api, "docs_save", &doc)?;
    let annotated = tool(&api, "annotations_save", &note)?;
    assert_eq!(saved["workflow_id"], id);
    assert_eq!(annotated["workflow_id"], id);
    let read = json!({"assignment":group,"id":"exports"});
    assert_eq!(tool(&api, "docs_read", &read)?, saved);
    api.ask("GET", "docs/exports", &Value::Null, 404)?;
    let submit = json!({"assignment":group,"position":1,
        "outputs":{"decision":"exports","notes":[annotated["id"]]}});
    let path = format!("assignments/{group}/submissions");
    fs::write(checkout.join("lib.rs"), "pub fn charge() {}\n")?;
    let stale = api.ask("POST", &path, &submit, 422)?;
    assert!(stale["message"].as_str().is_some_and(|s| s.contains("exports")), "{stale}");
    fs::write(checkout.join("lib.rs"), "pub fn pay() {}\n")?;
    let accepted = api.ask("POST", &path, &submit, 200)?;
    assert!(!checkout.exists());
    api.ask("POST", "tools/docs_save", &doc, 422)?;
    let apply = json!(application(&accepted)?);
    api.ask("POST", &format!("runs/{id}/applications"), &apply, 200)?;
    assert_eq!(api.ask("GET", "docs/exports", &Value::Null, 200)?, saved);

    // Check out only Git-visible files into another disposable repository.
    let other = super::repository("review-checkout")?;
    let repo = git2::Repository::open(root)?;
    let mut index = repo.index()?;
    index.add_all(["."], git2::IndexAddOption::DEFAULT, None)?;
    let mut options = git2::build::CheckoutBuilder::new();
    options.target_dir(other.path()).force();
    repo.checkout_index(Some(&mut index), Some(&mut options))?;
    assert!(!other.path().join(".stopslop/local").exists());
    let fresh = workflow::Project::open(other.path())?;
    assert!(fresh.runs()?.is_empty());
    assert_eq!(fresh.library().compare("workflow", "exports")?["origin"], "project");
    let server = super::http::Server::start(other.path())?;
    let api = server.api();
    assert_eq!(api.ask("GET", "docs/exports", &Value::Null, 200)?, saved);
    let url = format!("annotations/{}", annotated["id"]);
    assert_eq!(api.ask("GET", &url, &Value::Null, 200)?, annotated);
    Ok(())
}
