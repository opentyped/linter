use super::{http::Server, repository};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use workflow::Project;

const PREVIEWS: &str = "workflow-previews";

#[test]
fn preview_matches_the_agent_and_leaves_no_run_or_draft() -> Result<()> {
    let directory = repository("preview")?;
    let root = directory.path();
    Project::init(root)?;
    Project::seed(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let mut project = Project::open(root)?;
    let original = api.ask("GET", "catalog", &Value::Null, 200)?;
    let workflow = original["workflows"]
        .as_array()
        .context("workflows")?
        .iter()
        .find(|flow| flow["id"] == "packages")
        .context("packages workflow")?;
    let mut input = json!({"workflow":workflow, "stage":"scope", "mode":"full"});
    let preview = api.ask("POST", PREVIEWS, &input, 200)?;

    input["stage"] = json!("review");
    input["workflow"]["steps"][1]["tasks"] =
        json!(["design/extraction", "evaluate/generality", "design/extraction"]);
    let draft = api.ask("POST", PREVIEWS, &input, 200)?;
    let items = draft["assignments"].as_array().context("draft tasks")?;
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["item"]["position"], 2);
    assert_eq!(items[0]["item"]["task"]["id"], "design/extraction");
    assert!(items[0]["item"]["task"]["example"].as_str().is_some_and(|s| s.contains("**Result**")));
    assert_eq!(items[2]["item"]["position"], 4);
    assert_eq!(items[2]["item"]["task"], items[0]["item"]["task"]);
    assert!(items[1]["item"]["lessons"][0]["body"].is_string());

    input["stage"] = json!("missing");
    assert_eq!(api.ask("POST", PREVIEWS, &input, 400)?["kind"], "invalid_argument");
    assert_eq!(original, api.ask("GET", "catalog", &Value::Null, 200)?);
    assert!(project.runs()?.is_empty());

    let brief = project.start("packages", "Review src".into(), "full".into())?.brief();
    assert_eq!(preview["scope"], brief["scope"]);
    assert_eq!(preview["assignments"][0]["item"], brief["current"]);
    assert_eq!(preview["assignments"][0]["action"], brief["action"]);
    Ok(())
}

#[test]
fn a_task_write_requires_an_example_and_preserves_the_last_definition_on_error() -> Result<()> {
    let directory = repository("task-example")?;
    let root = directory.path();
    Project::init(root)?;
    Project::seed(root)?;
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
    edit.as_object_mut().context("task")?.remove("example");
    let error = api.ask("PUT", path, &edit, 400)?;
    assert_eq!(error["details"]["fields"][0]["field"], "example");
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
        assert_eq!(error, api.ask("POST", "tools/catalog_save", &json!({"item":edit}), 400)?);
    }
    assert_eq!(before, api.ask("GET", "catalog", &Value::Null, 200)?);
    edit["example"] = json!(
        "- **Input** Two readers count newlines.\n- **Action** Compare offsets.\n- **Result** Share the line lookup in position."
    );
    assert_eq!(api.ask("PUT", path, &edit, 200)?, edit);
    Ok(())
}
