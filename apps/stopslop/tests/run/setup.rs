//! Exercise both approval paths against the same running project.
use super::{STOPSLOP, http::Api};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write as _,
    path::Path,
    process::{Command, Stdio},
};

const GOAL: &str = "# Goal\n\
    ## Business case\nBilling teams copy parsers that drop quoted fields.\n\
    ## Essential now\nThe library must read every invoice field intact.\n\
    ## Exclusions\nNo CLI.\n\
    ## Economics\nThe billing team funds development.\n\
    ## Growth\nWhen a second team adopts it, publish versioned releases.\n\
    ## Vision\nEvery team imports invoices without manual fixes.";
const PRIORITIES: &str = "Keep CSV imports. Require quoted fields in the delivery instructions.";
const SPEC: &str = "layer \"core\" \"src\" { describe std \"Library\" }\n";

#[derive(Clone, Copy)]
enum Approval {
    Ui,
    Cli,
}

pub(super) fn verify(api: &Api<'_>, root: &Path) -> Result<()> {
    // A later proposal must not turn a scope decision into specification approval.
    let mut scope =
        workflow::Project::open(root)?.catalog()?.inspect(Some("workflow"), Some("scope"))?;
    let steps = scope["steps"].as_array_mut().context("missing scope stages")?;
    steps.push(json!({"name":"draft","tasks":["design/specification"]}));
    api.ask("PUT", "catalog/workflow/scope", &scope, 200)?;
    interview(api, root, "scope", Approval::Cli)?;
    interview(api, root, "start_new", Approval::Ui)?;
    interview(api, root, "start_new", Approval::Cli)
}

fn require_human(api: &Api<'_>, id: i64, mark: &Value) -> Result<()> {
    let before = api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?;
    assert_eq!(api.ask("POST", "tools/workflow_mark", mark, 403)?["kind"], "permission_denied");
    assert_eq!(
        api.ask("POST", "run/apply", &json!({"run":id}), 422)?["kind"],
        "failed_precondition"
    );
    let mut spoof = mark.clone();
    spoof["human"] = json!(true);
    api.ask("POST", "tools/workflow_mark", &spoof, 400)?;
    let after = api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?;
    assert_eq!(after, before);
    Ok(())
}

fn confirmation(
    root: &Path,
    id: i64,
    position: u64,
    flags: &[&str],
    input: &[u8],
) -> Result<std::process::Output> {
    let mut cli = Command::new(STOPSLOP)
        .arg("-C")
        .arg(root)
        .args(flags)
        .args(["workflow", "approve", &id.to_string(), &position.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    cli.stdin.take().context("no approval input")?.write_all(input)?;
    Ok(cli.wait_with_output()?)
}

fn approve_cli(api: &Api<'_>, root: &Path, id: i64, position: u64) -> Result<()> {
    let path = format!("runs/{id}");
    let before = api.ask("GET", &path, &Value::Null, 200)?;
    let hidden = confirmation(root, id, position, &["--json"], b"approve\n")?;
    assert_eq!(hidden.status.code(), Some(2));
    assert!(hidden.stdout.is_empty());
    assert_eq!(serde_json::from_slice::<Value>(&hidden.stderr)?["kind"], "failed_precondition");
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, before);
    let cancelled = confirmation(root, id, position, &[], b"no\n")?;
    let review = String::from_utf8(cancelled.stdout)?;
    let (evidence, subject) = if before["name"] == "scope" {
        (PRIORITIES, "guidance update only, with no code changes")
    } else {
        (SPEC, "exact proposal")
    };
    assert!(review.contains(GOAL) && review.contains(evidence));
    assert!(review.ends_with(&format!("Approve this {subject}? Type approve to confirm.\n")));
    assert_eq!(cancelled.status.code(), Some(2));
    assert!(String::from_utf8(cancelled.stderr)?.contains("approval cancelled"));
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, before);
    let output = confirmation(root, id, position, &[], b"approve\n")?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let note = format!("User approved the {subject} via CLI");
    assert!(String::from_utf8(output.stdout)?.contains(&note));
    Ok(())
}

fn verify_approval(api: &Api<'_>, id: i64, position: u64) -> Result<()> {
    let saved = api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?;
    let approval = saved["items"]
        .as_array()
        .context("missing checklist")?
        .iter()
        .find(|item| item["position"] == position)
        .context("approval disappeared")?;
    assert_eq!(approval["task"]["id"], "design/approval");
    assert_eq!(approval["status"], "done");
    Ok(())
}

fn interview(api: &Api<'_>, root: &Path, name: &str, approval: Approval) -> Result<()> {
    let start = json!({"name":name,"request":"Review the billing library"});
    let run = api.ask("POST", "run/start", &start, 200)?;
    let id = run["id"].as_i64().context("missing run id")?;
    let items = run["items"].as_array().context("missing checklist")?;
    let mut approved = false;
    for item in items {
        let task = item["task"]["id"].as_str().context("missing task")?;
        let position = item["position"].as_u64().context("missing position")?;
        let note = match task {
            "design/goal" => GOAL,
            "design/priorities" => PRIORITIES,
            "design/specification" => SPEC,
            "evaluate/consolidation" => {
                "Decision: Keep the agreed scope.\nAction: Checked the setup artifacts.\nNext: Present the next assignment."
            }
            _ => "Reviewed the fixture",
        };
        let mark = json!({"run":id,"position":position,"status":"done","note":note});
        match task {
            "design/approval" => {
                require_human(api, id, &mark)?;
                if matches!(approval, Approval::Ui) {
                    let response = api.ask("POST", "run/mark", &mark, 200)?;
                    assert_eq!(response["id"], id);
                    assert!(response["items"].is_array());
                    return verify_approval(api, id, position);
                }
                approve_cli(api, root, id, position)?;
                verify_approval(api, id, position)?;
                if name == "scope" {
                    return Ok(());
                }
                approved = true;
            }
            "change/goal" => {
                api.ask("POST", "run/mark", &mark, 422)?;
                let goal = json!({"id":"goal","template":"goal","files":[],"body":GOAL});
                api.ask("POST", "tools/docs_save", &goal, 200)?;
                assert_eq!(api.ask("GET", "docs/goal", &Value::Null, 200)?["body"], GOAL);
                api.ask("POST", "run/mark", &mark, 200)?;
            }
            "change/specification" => {
                ensure!(approved, "reached application without CLI approval");
                apply_spec(api, root, id)?;
                api.ask("POST", "run/mark", &mark, 200)?;
                return Ok(());
            }
            _ => {
                api.ask("POST", "run/mark", &mark, 200)?;
            }
        }
    }
    anyhow::bail!("setup never reached change/specification")
}

fn apply_spec(api: &Api<'_>, root: &Path, id: i64) -> Result<()> {
    assert!(!root.join("stopslop/stopslop.spec").exists());
    let before = api.ask("GET", "architecture", &Value::Null, 200)?;
    assert_eq!(before["locked"], false);
    assert_eq!(before["setup"], json!({"action":"resume","run":id}));
    assert_eq!(before["spec"], "");
    let applied = api.ask("POST", "run/apply", &json!({"run":id}), 200)?;
    assert_eq!(applied["id"], id);
    assert!(applied["items"].is_array());
    assert_eq!(fs::read_to_string(root.join("stopslop/stopslop.spec"))?, SPEC);
    let architecture = api.ask("GET", "architecture", &Value::Null, 200)?;
    assert_eq!(architecture["spec"], SPEC);
    assert_eq!(architecture["locked"], true);
    assert!(architecture.get("setup").is_none());
    Ok(())
}

#[test]
fn architecture_tracks_setup_without_creating_storage_or_runs() -> Result<()> {
    let directory = super::repository("setup-read")?;
    let root = directory.path();
    let server = super::http::Server::start(root)?;
    let api = server.api();
    let setup = || -> Result<Value> {
        Ok(api.ask("GET", "architecture", &Value::Null, 200)?["setup"].clone())
    };
    assert_eq!(
        setup()?,
        json!({"action":"terminal","overwrite":false,"commands":["stopslop init","stopslop seed"]})
    );
    assert!(root.join("stopslop/ui.json").is_file());
    assert!(!root.join("stopslop/stopslop.db").exists());
    workflow::Project::init(root)?;
    assert_eq!(
        setup()?,
        json!({"action":"terminal","overwrite":false,"commands":["stopslop seed"]})
    );
    workflow::Project::seed(root)?;
    assert_eq!(setup()?, json!({"action":"start"}));
    let mut project = workflow::Project::open(root)?;
    assert!(project.runs()?.is_empty());
    project.delete("workflow", "start_new")?;
    assert_eq!(
        setup()?,
        json!({"action":"terminal","overwrite":true,"commands":["stopslop seed"]})
    );
    let run = project.start("start_existing", "Adopt".into(), "full".into())?;
    project.start("refactor", "Review".into(), "full".into())?;
    assert_eq!(setup()?, json!({"action":"resume","run":run.id}));
    assert_eq!(project.runs()?.len(), 2);
    Ok(())
}
