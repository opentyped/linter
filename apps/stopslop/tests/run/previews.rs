use super::{http::Server, repository};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use workflow::Project;

const PREVIEWS: &str = "workflow-previews";

fn check_repeated_assignments(draft: &Value) -> Result<()> {
    let items = draft["assignments"].as_array().context("draft tasks")?;
    assert_eq!(items.len(), 6);
    assert_eq!(items[5]["item"]["task"]["id"], "evaluate/consolidation");
    let items = &items[2..];
    assert_eq!(items[0]["item"]["position"], 18);
    assert_eq!(items[0]["item"]["task"]["id"], "evaluate/duplication");
    assert!(items[0]["item"]["task"]["example"].as_str().is_some_and(|s| s.contains("**Result**")));
    assert_eq!(items[2]["item"]["position"], 20);
    assert_eq!(items[2]["item"]["task"], items[0]["item"]["task"]);
    assert!(items[1]["item"]["lessons"][0]["body"].is_string());
    Ok(())
}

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
    let mut input = json!({"workflow":workflow, "stage":"blind", "mode":"full"});
    let preview = api.ask("POST", PREVIEWS, &input, 200)?;

    input["stage"] = json!("review");
    let steps = input["workflow"]["steps"].as_array_mut().context("stages")?;
    let review = steps.iter_mut().find(|step| step["name"] == "review").context("review")?;
    assert_eq!(review["parallel"], true);
    review["parallel"] = json!(false);
    review["tasks"] = json!([
        "evaluate/architecture",
        "evaluate/concepts",
        "evaluate/duplication",
        "evaluate/generality",
        "evaluate/duplication"
    ]);
    let draft = api.ask("POST", PREVIEWS, &input, 200)?;
    check_repeated_assignments(&draft)?;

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
    for (field, invalid) in [
        ("done", "All good"),
        ("goal", "Use `code_expand` to find the method."),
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
        "- **Input** `src/lines.rs` counts newlines in two readers.\n- **Action** Compare offsets.\n- **Result** Share the line lookup in position."
    );
    assert_eq!(api.ask("PUT", path, &edit, 200)?, edit);
    let restored =
        Project::open(root)?.catalog()?.inspect(Some("task"), Some("design/extraction"))?;
    assert_eq!(restored, edit);
    Ok(())
}
