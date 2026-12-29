//! The UI, its tools and the CLI share one project's catalog and approvals.

use std::{fs, path::Path, process::Command};

use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};

use super::{
    STOPSLOP,
    http::{Api, Server},
    repository,
};

fn tool(api: &Api<'_>, name: &str, args: &Value) -> Result<Value> {
    let reply = api.ask("POST", &format!("tools/{name}"), args, 200)?;
    Ok(serde_json::from_str(reply["result"].as_str().context("tool result")?)?)
}

fn has_skill(api: &Api<'_>, skill: &Value) -> Result<bool> {
    let catalog = api.ask("GET", "catalog", &Value::Null, 200)?;
    Ok(catalog["skills"].as_array().context("missing skills")?.contains(skill))
}

fn put_catalog(api: &Api<'_>) -> Result<()> {
    let path = "catalog/skill/testing%2Fexample";
    let item = json!({"id":"testing/example","body":"# Original"});
    let other = api.foreign_origin();
    assert_eq!(other.ask("PUT", path, &item, 403)?["kind"], "permission_denied");
    assert_eq!(other.raw("PUT", &format!("/api/{path}"), "{", 403)?["kind"], "permission_denied");
    assert!(!has_skill(api, &item)?);
    assert_eq!(api.ask("PUT", path, &item, 200)?, item);
    let updated = json!({"id":"testing/example","body":"# Edited"});
    for _ in 0..2 {
        assert_eq!(api.ask("PUT", "catalog/skill/testing/example", &updated, 200)?, updated);
    }
    let read = json!({"kind":"skill","id":"testing/example"});
    let result = api.ask("POST", "tools/catalog_read", &read, 200)?;
    assert_eq!(
        serde_json::from_str::<Value>(result["result"].as_str().context("tool result")?)?,
        updated
    );
    for (url, field) in
        [("catalog/task/testing/example", "kind"), ("catalog/skill/testing/other", "id")]
    {
        let err = api.ask("PUT", url, &item, 400)?;
        assert_eq!(err["details"]["fields"][0]["field"], field);
    }
    api.ask("PUT", path, &json!({"id":item["id"],"body":"bad","steps":[]}), 400)?;
    let bad =
        json!({"id":"bad","description":"bad","steps":[{"name":"test","tasks":["missing/task"]}]});
    let before = api.ask("GET", "catalog", &Value::Null, 200)?;
    let required = api.ask("DELETE", "catalog/task/evaluate/consolidation", &Value::Null, 422)?;
    assert_eq!(required["kind"], "failed_precondition");
    let error = api.ask("PUT", "catalog/workflow/bad", &bad, 422)?;
    assert_eq!(error["kind"], "failed_precondition");
    assert_eq!(api.ask("GET", "catalog", &Value::Null, 200)?, before);
    assert!(has_skill(api, &updated)?);
    assert!(!has_skill(api, &item)?);
    api.ask("DELETE", path, &Value::Null, 200)?;
    Ok(())
}

fn catalog(api: &Api<'_>, root: &Path) -> Result<()> {
    let tools = api.ask("GET", "tools", &Value::Null, 200)?;
    let tools = tools.as_array().context("missing tools")?;
    assert!(tools.iter().any(|tool| tool["name"] == "catalog_save"));
    let skill = json!({"id":"testing/example","body":"# Check the result"});
    let save = json!({"item":skill});
    let other = api.foreign_origin();
    other.ask("POST", "tools/catalog_save", &save, 403)?;
    let override_dir = json!({"item":skill,"directory":root.canonicalize()?});
    let error = api.ask("POST", "tools/catalog_save", &override_dir, 403)?;
    assert!(error["message"].as_str().is_some_and(|text| text.contains("directory")), "{error}");
    assert!(!has_skill(api, &skill)?);
    api.ask("POST", "catalog/skill", &save["item"], 404)?;
    api.ask("POST", "tools/catalog_save", &save, 200)?;
    other.ask("DELETE", "catalog/skill/testing/example", &Value::Null, 403)?;
    api.raw("DELETE", "/api/catalog/skill/testing/example", "{", 400)?;
    assert!(has_skill(api, &skill)?);
    api.ask("DELETE", "catalog/skill/testing/example", &Value::Null, 200)?;
    assert!(!has_skill(api, &skill)?);
    for id in ["testing%2Fexample", "testing%2fexample"] {
        api.ask("POST", "tools/catalog_save", &save, 200)?;
        api.ask("DELETE", &format!("catalog/skill/{id}"), &json!({}), 200)?;
        assert!(!has_skill(api, &skill)?);
    }
    Ok(())
}

fn missing_file(api: &Api<'_>, encoded: &str, doc: &Value) -> Result<()> {
    let mut broken = doc.clone();
    broken["files"] = json!(["gone.py"]);
    let missing = api.ask("PUT", encoded, &broken, 404)?;
    assert_eq!(missing, api.ask("POST", "tools/docs_save", &broken, 404)?);
    assert_eq!(missing["reason"], "missing_file");
    assert_eq!(missing["details"]["fields"][0]["field"], "files[0]");
    Ok(())
}

fn docs(api: &Api<'_>, root: &Path) -> Result<()> {
    let file = root.join("api.py");
    fs::write(&file, "version = 1")?;
    let path = "docs/testing/api";
    let encoded = "docs/testing%2Fapi";
    let mut doc =
        json!({"id":"testing/api","template":"note","files":["api.py"],"body":"Version one"});
    let read = json!({"id":doc["id"]});
    api.ask("PUT", "docs/testing/other", &doc, 400)?;
    missing_file(api, encoded, &doc)?;
    let mut oversized = doc.clone();
    oversized["body"] = json!("😀".repeat(2001));
    let error = api.ask("PUT", encoded, &oversized, 400)?;
    assert_eq!(error["details"]["fields"][0]["field"], "body");
    assert_eq!(error, api.ask("POST", "tools/docs_save", &oversized, 400)?);
    let saved = api.ask("PUT", encoded, &doc, 200)?;
    assert_eq!(saved["body"], doc["body"]);
    assert_eq!(api.ask("GET", path, &Value::Null, 200)?, saved);
    assert_eq!(tool(api, "docs_read", &read)?, saved);
    document_lists(api, &doc)?;
    fs::write(file, "version = 2")?;
    doc["body"] = json!("Version two");
    doc["revision"].clone_from(&saved["revision"]);
    let conflict = api.ask("PUT", path, &doc, 409)?;
    assert_eq!(conflict["reason"], "stale_revision");
    assert_eq!(api.ask("POST", "tools/docs_save", &doc, 409)?, conflict);
    let latest = api.ask("GET", encoded, &Value::Null, 200)?;
    assert_eq!(latest["body"], saved["body"]);
    assert_eq!(latest["stale"], true);
    assert_ne!(latest["revision"], saved["revision"]);
    doc["revision"].clone_from(&latest["revision"]);
    let fresh = api.ask("PUT", path, &doc, 200)?;
    assert_eq!(fresh["body"], doc["body"]);
    assert_eq!(fresh["stale"], false);
    assert_eq!(fresh["changed"], json!([]));
    assert_eq!(tool(api, "docs_read", &read)?, fresh);
    Ok(())
}

fn document_lists(api: &Api<'_>, doc: &Value) -> Result<()> {
    let outline = json!({"id":"review","description":"Team review","starter":"# Review"});
    let created = api.ask("POST", "templates", &outline, 200)?;
    assert_eq!(created, tool(api, "docs_templates_read", &json!({"id":"review"}))?);
    api.ask("POST", "templates", &outline, 409)?;
    let templates = api.ask("GET", "templates", &Value::Null, 200)?;
    assert_eq!(templates, tool(api, "docs_templates_read", &json!({}))?["templates"]);
    assert!(templates.as_array().context("missing templates")?.iter().any(|t| t["id"] == "note"));

    let page = api.ask("GET", "docs", &Value::Null, 200)?;
    assert_eq!(page, tool(api, "docs_read", &json!({}))?);
    assert!(page["folders"].is_array());
    assert_eq!(page["documents"][0]["id"], doc["id"]);
    assert!(page["documents"][0].get("body").is_none());

    Ok(())
}

fn openapi(api: &Api<'_>) -> Result<()> {
    let export = Command::new(STOPSLOP).args(["-C", "no-project-needed", "openapi"]).output()?;
    ensure!(export.status.success(), "{}", String::from_utf8_lossy(&export.stderr));
    ensure!(
        export.stdout == fs::read("ui/openapi.json")?,
        "UI contract is stale. From the repository root, run npm --prefix apps/stopslop/ui run contract"
    );
    let document = api.send("GET", "/openapi.json", &Value::Null, 200)?;
    assert_eq!(document, serde_json::from_slice::<Value>(&export.stdout)?);
    let statuses = document["x-error-statuses"].as_object().context("missing error status map")?;
    let kinds: Vec<error::Kind> =
        serde_json::from_value(document["components"]["schemas"]["Kind"]["enum"].clone())?;
    assert_eq!(statuses.len(), kinds.len());
    for kind in kinds {
        assert_eq!(statuses[kind.as_str()], kind.http_status());
    }
    for request in ["Apply", "Mark"] {
        assert_eq!(document["components"]["schemas"][request]["properties"]["run"]["minimum"], 1);
    }
    let schema = &document["components"]["schemas"]["Error"];
    assert!(schema["properties"]["reason"].is_object());
    assert!(schema["properties"].get("source").is_none());
    let routes = [
        ("get", "/openapi.json", "getOpenApi"),
        ("get", "/map.json", "getMap"),
        ("get", "/problems.json", "getProblems"),
        ("get", "/api/architecture", "getArchitecture"),
        ("get", "/api/descriptions/{name}", "getDescription"),
        ("get", "/api/logs", "listLogs"),
        ("get", "/api/logs/before/{id}", "listOlderLogs"),
        ("get", "/api/catalog", "getCatalog"),
        ("put", "/api/catalog/{kind}/{id}", "putCatalogItem"),
        ("delete", "/api/catalog/{kind}/{id}", "deleteCatalogItem"),
        ("get", "/api/docs", "listDocs"),
        ("get", "/api/docs/{id}", "getDoc"),
        ("put", "/api/docs/{id}", "putDoc"),
        ("get", "/api/annotations", "listAnnotations"),
        ("post", "/api/annotation-targets", "createAnnotationTarget"),
        ("post", "/api/annotations", "createAnnotation"),
        ("get", "/api/annotations/{id}", "getAnnotation"),
        ("put", "/api/annotations/{id}", "putAnnotation"),
        ("delete", "/api/annotations/{id}", "deleteAnnotation"),
        ("get", "/api/templates", "listTemplates"),
        ("post", "/api/templates", "createTemplate"),
        ("get", "/api/tools", "listTools"),
        ("post", "/api/tools/{name}", "callTool"),
        ("post", "/api/selections", "createSelection"),
        ("post", "/api/workflow-previews", "createWorkflowPreview"),
        ("get", "/api/runs", "listRuns"),
        ("get", "/api/runs/{id}", "getRun"),
        ("post", "/api/run/start", "startRun"),
        ("post", "/api/run/mark", "markRun"),
        ("post", "/api/run/apply", "applyRun"),
    ];
    let paths = document["paths"].as_object().context("missing paths")?;
    assert_eq!(
        paths.values().filter_map(Value::as_object).map(serde_json::Map::len).sum::<usize>(),
        routes.len()
    );
    let other = api.foreign_origin();
    for (method, path, id) in routes {
        assert_eq!(paths[path][method]["operationId"], id);
        for status in ["400", "403", "404", "409", "422", "500", "503"] {
            let response = &paths[path][method]["responses"][status];
            assert_eq!(
                response["content"]["application/json"]["schema"]["$ref"],
                "#/components/schemas/Error",
                "{id} {status}"
            );
        }
        let url = path
            .replace("{name}", "workflow_status")
            .replace("{kind}/{id}", "skill/testing/example");
        other.send(&method.to_uppercase(), &url, &Value::Null, 403)?;
    }
    Ok(())
}

fn stale_position(api: &Api<'_>, run: &Value) -> Result<()> {
    let stale = json!({"run":run["id"],"position":2,"status":"active","note":"wrong position"});
    let conflict = api.ask("POST", "run/mark", &stale, 409)?;
    assert_eq!(conflict["kind"], "aborted");
    assert_eq!(conflict["reason"], "stale_position");
    assert_eq!(conflict["details"]["metadata"]["expected"], "1");
    assert_eq!(conflict["details"]["metadata"]["run"], run["id"].to_string());
    let forwarded = api.ask("POST", "tools/workflow_mark", &stale, 409)?;
    assert_eq!(forwarded, conflict);
    Ok(())
}

fn invalid_field(error: &Value, name: &str) {
    assert_eq!(error["kind"], "invalid_argument");
    let field = &error["details"]["fields"][0];
    assert_eq!(field["field"], name, "{error}");
    assert!(field["message"].as_str().is_some_and(|text| !text.is_empty()), "{error}");
}

fn empty_history(api: &Api<'_>) -> Result<Value> {
    let definitions = api.ask("GET", "catalog", &Value::Null, 200)?;
    assert!(definitions.get("runs").is_none());
    assert_eq!(api.ask("GET", "runs", &Value::Null, 200)?, json!([]));
    assert_eq!(api.ask("GET", "runs/1", &Value::Null, 404)?["kind"], "not_found");
    for path in ["runs/abc", "runs/0", "runs/-1"] {
        invalid_field(&api.ask("GET", path, &Value::Null, 400)?, "id");
    }
    Ok(definitions)
}

fn contracts(api: &Api<'_>) -> Result<()> {
    let unknown = api.ask("POST", "tools/workflow_approve", &json!([]), 404)?;
    assert_eq!(unknown["kind"], "not_found");
    assert_eq!(unknown["message"], "tool unavailable");
    let start = json!({"name":"refactor","request":"Review the API"});
    for path in ["run/start/", "run/missing"] {
        assert_eq!(api.ask("POST", path, &start, 404)?["message"], "unknown run command");
    }
    let mut extra = start.clone();
    extra["human"] = json!(true);
    for path in ["run/start", "tools/workflow_start"] {
        let error = api.ask("POST", path, &extra, 400)?;
        invalid_field(&error, "human");
    }
    let wrong = json!({"name":"refactor","request":{"private-key":"private-value"}});
    for path in ["run/start", "tools/workflow_start"] {
        let error = api.ask("POST", path, &wrong, 400)?;
        invalid_field(&error, "request");
        assert_eq!(error["details"]["fields"][0]["message"], "expected string");
        assert!(!error.to_string().contains("private"));
    }
    let definitions = empty_history(api)?;
    let run = api.ask("POST", "run/start", &start, 200)?;
    assert_eq!(run["mode"], "full");
    assert_eq!(run["marks"], json!(["done", "blocked", "active"]));
    stale_position(api, &run)?;
    let active = json!({"run":run["id"],"position":1,"status":"active"});
    let missing = api.ask("POST", "run/mark", &active, 400)?;
    invalid_field(&missing, "note");
    let mut forged = active.clone();
    forged["human"] = json!(true);
    forged["note"] = json!("no approval");
    let error = api.ask("POST", "run/mark", &forged, 400)?;
    invalid_field(&error, "human");
    assert_eq!(api.ask("GET", "catalog", &Value::Null, 200)?, definitions);
    assert_eq!(
        api.ask("GET", "runs", &Value::Null, 200)?,
        json!([{"id":run["id"],"name":"refactor","status":"pending"}])
    );
    assert_eq!(api.ask("GET", &format!("runs/{}", run["id"]), &Value::Null, 200)?, run);
    claim(api, &run, &active)
}

fn claim(api: &Api<'_>, run: &Value, active: &Value) -> Result<()> {
    let brief = tool(api, "workflow_mark", active)?;
    assert_eq!(brief["current"]["status"], "active");
    assert!(brief.get("items").is_none());
    assert_eq!(api.ask("GET", "runs", &Value::Null, 200)?[0]["status"], "active");
    let saved = api.ask("GET", &format!("runs/{}", run["id"]), &Value::Null, 200)?;
    assert_eq!(saved["marks"], brief["next"]["statuses"]);
    assert_eq!(saved["marks"], json!(["done", "blocked"]));
    let retried = json!({"run":run["id"],"position":1,"status":"active","note":"late note"});
    rejected_mark(api, &retried, 409, "already_active")?;
    Ok(())
}

#[test]
fn ui_and_cli_share_the_workflow() -> Result<()> {
    let directory = repository("workflow-ui")?;
    let root = directory.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    put_catalog(&api)?;
    openapi(&api)?;
    catalog(&api, root)?;
    docs(&api, root)?;
    contracts(&api)?;
    super::setup::verify(&api, root)?;
    stale_document(&api, root)?;
    selections(&api, root)
}

fn selection(api: &Api<'_>, name: &str, args: &Value) -> Result<Value> {
    let page = api.ask("POST", "selections", &json!({(name):args}), 200)?;
    assert_eq!(page, tool(api, name, args)?, "{name} {args}");
    Ok(page)
}

fn selections(api: &Api<'_>, root: &Path) -> Result<()> {
    fs::write(
        root.join("billing.py"),
        "def charge(amount):\n    return amount\n\ndef pay():\n    return charge(2)\n",
    )?;
    fs::write(root.join("cash.py"), "def charge(amount):\n    return amount\n")?;
    let mut search = json!({"query":"charge","limit":1});
    let first = selection(api, "code_search", &search)?;
    assert_eq!(first["next"], 1);
    search["offset"] = first["next"].clone();
    let second = selection(api, "code_search", &search)?;
    assert!(second.get("next").is_none());
    let mut targets = Vec::new();
    for page in [&first, &second] {
        let hit = &page["files"][0]["items"][0];
        assert_eq!(hit["role"], "match");
        targets.push(hit["target"].as_str().context("missing search target")?);
    }
    targets.sort_unstable();
    assert_eq!(targets, ["billing.py:1", "cash.py:1"]);

    let outline =
        selection(api, "code_outline", &json!({"targets":["billing.py"],"kind":"function"}))?;
    let function = &outline["files"][0]["items"][0];
    assert_eq!(function["role"], "function");
    assert_eq!(function["target"], targets[0]);
    let args = json!({"targets":[function["target"]]});
    let expanded = selection(api, "code_expand", &args)?;
    let selected = &expanded["files"][0]["items"][0];
    assert_eq!(selected["role"], "selected");
    assert_eq!(
        selected["source"].as_str().context("missing source")?.trim_end(),
        "def charge(amount):\n    return amount"
    );
    let impact = selection(api, "code_impact", &args)?;
    let consumer = &impact["files"][0]["items"][0];
    assert_eq!(consumer["role"], "consumer");
    assert_eq!(consumer["target"], "billing.py:4");

    for body in [
        json!({"code_expand":{"targets":[function["target"]],"depth":4}}),
        json!({"code_impact":{"targets":[function["target"]],"depth":0}}),
        json!({"code_search":{"query":"charge","directory":root}}),
        json!({"code_search":search,"code_expand":args}),
    ] {
        let error = api.ask("POST", "selections", &body, 400)?;
        assert_eq!(error["kind"], "invalid_argument", "{body}: {error}");
    }
    Ok(())
}

fn rejected_mark(api: &Api<'_>, mark: &Value, status: u16, reason: &str) -> Result<()> {
    let path = format!("runs/{}", mark["run"]);
    let before = api.ask("GET", &path, &Value::Null, 200)?;
    let error = api.ask("POST", "run/mark", mark, status)?;
    assert_eq!(error["reason"], reason);
    assert_eq!(error["details"]["metadata"]["run"], mark["run"].to_string());
    assert_eq!(api.ask("POST", "tools/workflow_mark", mark, status)?, error);
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, before);
    Ok(())
}

fn completed_run(api: &Api<'_>) -> Result<()> {
    let start = json!({"name":"audit","request":"Check the history"});
    let run = api.ask("POST", "run/start", &start, 200)?;
    let mark = json!({"run":run["id"],"position":1,"status":"done","note":"reviewed"});
    api.ask("POST", "run/mark", &mark, 200)?;
    let close = json!({"run":run["id"], "position":2, "status":"done",
        "note":"Decision: Keep the current history.\nAction: Checked the audit.\nNext: No further edits."});
    api.ask("POST", "run/mark", &close, 200)?;
    rejected_mark(api, &mark, 422, "run_complete")?;
    let history = api.ask("GET", "runs", &Value::Null, 200)?;
    assert_eq!(history[0], json!({"id":run["id"],"name":"audit","status":"complete"}));
    assert_eq!(history[1]["name"], "start_new");
    Ok(())
}

fn stale_document(api: &Api<'_>, root: &Path) -> Result<()> {
    let flow = json!({"id":"audit","description":"Review code",
        "steps":[{"name":"review","tasks":["describe/scope"]}]});
    api.ask("POST", "tools/catalog_save", &json!({"item":flow}), 200)?;
    completed_run(api)?;
    let file = root.join("balance.py");
    fs::write(&file, "balance = 1")?;
    let doc =
        json!({"id":"balance","template":"note","body":"Initial balance","files":["balance.py"]});
    api.ask("POST", "tools/docs_save", &doc, 200)?;
    let run =
        api.ask("POST", "run/start", &json!({"name":"audit","request":"Review code"}), 200)?;
    fs::write(file, "balance = 2")?;
    let mark = json!({"run":run["id"],"position":1,"status":"done","note":"reviewed"});
    let error = api.ask("POST", "run/mark", &mark, 422)?;
    assert_eq!(error["kind"], "failed_precondition");
    assert_eq!(error["reason"], "stale_document");
    assert_eq!(error["details"]["metadata"]["id"], "balance");
    let cli = Command::new(STOPSLOP)
        .arg("-C")
        .arg(root)
        .args(["--json", "workflow", "mark", &run["id"].to_string(), "1", "done", "reviewed"])
        .output()?;
    assert_eq!(cli.status.code(), Some(2));
    assert_eq!(serde_json::from_slice::<Value>(&cli.stderr)?, error);
    Ok(())
}

#[test]
fn custom_approval_never_looks_like_an_ordinary_task() -> Result<()> {
    let dir = repository("custom")?;
    let root = dir.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let flow = json!({"id":"review","description":"Approve delivery",
        "steps":[{"name":"decision","tasks":["design/approval"]}]});
    tool(&api, "catalog_save", &json!({"item":flow}))?;
    let run =
        api.ask("POST", "run/start", &json!({"name":"review","request":"Accept delivery"}), 200)?;
    assert_eq!(run["items"][0]["operation"], "approval");
    assert_eq!(run["marks"], json!(["blocked", "active"]));
    let cli = Command::new(STOPSLOP).arg("-C").arg(root).args(["workflow", "status"]).output()?;
    let text = String::from_utf8(cli.stdout)?;
    assert!(text.contains("stopslop workflow mark 1 1 <blocked|active>"), "{text}");
    assert!(text.contains("stopslop workflow approve 1 1"), "{text}");
    let (reader, writer) = std::io::pipe()?;
    drop(reader);
    let (input, mut reply) = std::io::pipe()?;
    std::io::Write::write_all(&mut reply, b"approve\n")?;
    drop(reply);
    let result = Command::new(STOPSLOP)
        .arg("-C")
        .arg(root)
        .args(["workflow", "approve", "1", "1"])
        .stdin(input)
        .stdout(writer)
        .output()?;
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(api.ask("GET", "runs/1", &Value::Null, 200)?, run);
    let mark = json!({"run":run["id"],"position":1,"status":"done","note":"Reviewed"});
    api.ask("POST", "tools/workflow_mark", &mark, 403)?;
    let approved = api.ask("POST", "run/mark", &mark, 200)?;
    assert_eq!(approved["ready"], json!([2]));
    let close = json!({"run":run["id"], "position":2, "status":"done",
        "note":"Decision: Deliver.\nAction: Recorded approval.\nNext: Ship the approved version."});
    let completed = api.ask("POST", "run/mark", &close, 200)?;
    assert_eq!(completed["marks"], json!([]));
    Ok(())
}

#[test]
fn process_documents_match_the_editor_examples() -> Result<()> {
    let directory = repository("document-sections")?;
    let root = directory.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let cases: Vec<(String, bool, String)> =
        serde_json::from_slice(&fs::read("ui/tests/sections.json")?)?;
    let mut failures = Vec::new();
    for (id, valid, body) in cases {
        let input = serde_json::from_value(json!({"id":id,"template":"process","body":body}))?;
        let result = store::docs::save(root, input);
        if result.is_ok() != valid {
            failures.push(id);
        } else if let Err(error) = result {
            assert_eq!(error::Error::from(error).kind, error::Kind::InvalidArgument);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    Ok(())
}

#[test]
fn missing_run_diagnostics_match_on_the_cli_and_http() -> Result<()> {
    let directory = repository("missing-run")?;
    let root = directory.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let cli = |id: &str| -> Result<Value> {
        let output = Command::new(STOPSLOP)
            .current_dir(root)
            .args(["--json", "workflow", "status", id])
            .output()?;
        assert_eq!(output.status.code(), Some(2));
        Ok(serde_json::from_slice(&output.stderr)?)
    };
    let missing = cli("42")?;
    assert_eq!(missing["reason"], "missing_run");
    assert_eq!(missing["details"]["metadata"], json!({"run":"42"}));
    invalid_field(&cli("0")?, "run");
    let run = api.ask("POST", "run/start", &json!({"name":"design","request":"Project"}), 200)?;
    let missing = cli("42")?;
    assert_eq!(missing["details"]["metadata"]["latest"], "1");
    assert_eq!(api.ask("GET", "runs/42", &Value::Null, 404)?, missing);
    for route in ["run/apply", "run/mark"] {
        let body = |run| {
            if route == "run/apply" {
                json!({"run":run})
            } else {
                json!({"run":run,"position":1,"status":"active","note":""})
            }
        };
        assert_eq!(api.ask("POST", route, &body(42), 404)?, missing);
        invalid_field(&api.ask("POST", route, &body(0), 400)?, "run");
    }
    assert_eq!(api.ask("GET", "runs/1", &Value::Null, 200)?, run);
    Ok(())
}
