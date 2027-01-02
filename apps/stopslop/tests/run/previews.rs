use super::{http::Server, repository};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use workflow::Project;

const PREVIEWS: &str = "workflow-previews";

fn check_repeated_assignments(draft: &Value) -> Result<()> {
    let items = draft["assignments"].as_array().context("draft tasks")?;
    assert_eq!(items.len(), 5);
    assert!(items.iter().all(|item| item["group"] == "combined"));
    let items = &items[2..];
    assert_eq!(items[0]["position"], 3);
    assert_eq!(items[0]["task"]["id"], "evaluate/duplication");
    assert!(items[0]["task"]["example"].as_str().is_some_and(|s| s.contains("**Result**")));
    assert_eq!(items[2]["position"], 5);
    assert_eq!(items[2]["task"], items[0]["task"]);
    assert!(items[1]["lessons"][0]["body"].is_string());
    Ok(())
}

#[test]
fn preview_matches_the_agent_and_leaves_no_run_or_draft() -> Result<()> {
    let directory = repository("preview")?;
    let root = directory.path();
    Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let project = Project::open(root)?;
    let original = api.ask("GET", "catalog", &Value::Null, 200)?;
    let workflow = original["workflows"]
        .as_array()
        .context("workflows")?
        .iter()
        .find(|flow| flow["id"] == "packages")
        .context("packages workflow")?;
    let mut input = json!({"workflow":workflow, "stage":"requirements", "mode":"full"});
    let preview = api.ask("POST", PREVIEWS, &input, 200)?;
    let task = &preview["assignments"][0];
    let guide = task["output_guide"].as_str().context("preview output requirements")?;
    assert!(
        guide.contains("`brief` (short Markdown string)") && !guide.contains("## Output format"),
        "{guide}"
    );
    assert!(!guide.contains("additionalProperties") && !guide.contains("```json"));
    assert!(task.get("markdown").is_none());

    input["stage"] = json!("review");
    let stages = input["workflow"]["stages"].as_array().context("stages")?;
    let index = stages.iter().position(|stage| stage["name"] == "review").context("review")?;
    let review = &mut input["workflow"]["stages"][index];
    assert_eq!(review["groups"].as_array().context("review groups")?.len(), 3);
    review["groups"] = json!([{
        "name":"combined","objective":"Compare ownership and duplication.",
        "tasks":["evaluate/architecture","evaluate/concepts","evaluate/duplication",
                 "evaluate/generality","evaluate/duplication"]
    }]);
    assert_eq!(api.ask("POST", PREVIEWS, &input, 400)?["kind"], "invalid_argument");
    input["workflow"]["stages"][index]["groups"][0]["tasks"][4] =
        json!({"task":"evaluate/duplication","as":"recheck"});
    let draft = api.ask("POST", PREVIEWS, &input, 200)?;
    check_repeated_assignments(&draft)?;

    input["mode"] = json!("plan");
    input["stage"] = json!("evidence");
    let excluded = api.ask("POST", PREVIEWS, &input, 200)?;
    assert_eq!(excluded["assignments"], json!([]));
    assert_eq!(original, api.ask("GET", "catalog", &Value::Null, 200)?);
    assert!(project.runs()?.is_empty());

    let request = json!({"name":"packages","request":"Review src"});
    let run = api.ask("POST", "runs", &request, 200)?;
    let id = run["id"].as_i64().context("run id")?;
    let frozen = api.ask("GET", &format!("runs/{id}/previews/requirements"), &Value::Null, 200)?;
    assert_eq!(preview, frozen);
    let group = run["stages"][0]["assignments"][0]["id"].as_str().context("group")?;
    let brief = project.brief(group)?;
    assert_eq!(preview["assignments"][0]["task"], json!(brief.current.task));
    assert_eq!(preview["assignments"][0]["lessons"], json!(brief.current.skills));
    assert!(brief.workspace.worktree.is_none());
    Ok(())
}

#[test]
fn a_task_write_requires_an_example_and_preserves_the_last_definition_on_error() -> Result<()> {
    let directory = repository("task-example")?;
    let root = directory.path();
    Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let path = "catalog/task/design/extraction";
    let before = api.ask("GET", "catalog", &Value::Null, 200)?;
    let mut edit = before["tasks"]
        .as_array()
        .context("tasks")?
        .iter()
        .find(|t| t["id"] == "design/extraction")
        .context("extraction")?
        .clone();
    for (field, invalid) in [
        ("done", "All good"),
        ("instructions", "Use `code_expand` to find the method."),
        (
            "example",
            "- **Input** `../src/pay.rs` opens a file.\n- **Action** Trace checkout.\n- **Result** One caller.",
        ),
    ] {
        let mut candidate = edit.clone();
        candidate[field] = json!(invalid);
        let http = api.ask("PUT", path, &candidate, 400)?;
        let tool = api.ask("POST", "tools/catalog_save", &json!({"item":candidate}), 400)?;
        assert_eq!(http, tool);
        assert_eq!(http["details"]["fields"][0]["field"], field);
    }
    edit.as_object_mut().context("task")?.remove("example");
    let error = api.ask("PUT", path, &edit, 400)?;
    assert_eq!(error["details"]["fields"][0]["field"], "body");
    for malformed in [
        "  \n ",
        "x",
        "- **Input** A\n- **Action** B",
        "- **Input** A\n- **Action**   \n- **Result** C",
        "- **Input** A\n- **Input** B\n- **Result** C",
        "- **Action** A\n- **Input** B\n- **Result** C",
        "- **Input** A\n- **Action** B\n- **Result** C\nD",
        "    - **Input** A\n    - **Action** B\n    - **Result** C",
        "\t- **Input** A\n\t- **Action** B\n\t- **Result** C",
    ] {
        edit["example"] = json!(malformed);
        let error = api.ask("PUT", path, &edit, 400)?;
        assert_eq!(error["details"]["fields"][0]["field"], "example");
        assert_eq!(error, api.ask("POST", "tools/catalog_save", &json!({"item":edit}), 400)?);
    }
    assert_eq!(before, api.ask("GET", "catalog", &Value::Null, 200)?);
    edit["example"] = json!(
        "- **Input** `src/lines.rs` counts newlines in two readers.\n- **Action** Compare offsets.\n- **Result** Share the line lookup in position."
    );
    assert_eq!(api.ask("PUT", path, &edit, 200)?, edit);
    let restored = Project::open(root)?
        .library()
        .catalog()?
        .inspect(Some("task"), Some("design/extraction"))?;
    assert_eq!(restored, edit);
    Ok(())
}
