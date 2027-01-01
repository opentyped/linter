//! The UI, its tools and the CLI share one project's catalog and approvals.

use std::{fs, io::Write as _, path::Path, process::Command};

use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};

use super::{
    STOPSLOP,
    http::{Api, Server},
    repository,
};

pub(super) fn tool(api: &Api<'_>, name: &str, args: &Value) -> Result<Value> {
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
    api.ask("PUT", path, &json!({"id":item["id"],"body":"bad","stages":[]}), 400)?;
    let bad = json!({"id":"bad","description":"Review code","stages":[
        {"name":"test","groups":[{"name":"api","objective":"Review exports","tasks":["missing/task"]}]}
    ]});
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

#[test]
fn published_openapi_matches_the_cli_and_server() -> Result<()> {
    let dir = repository("workflow-contract")?;
    let server = Server::start(dir.path())?;
    let api = server.api();
    let export = Command::new(STOPSLOP).args(["-C", "no-project-needed", "openapi"]).output()?;
    ensure!(export.status.success(), "{}", String::from_utf8_lossy(&export.stderr));
    let document = api.send("GET", "/openapi.json", &Value::Null, 200)?;
    assert_eq!(document, serde_json::from_slice::<Value>(&export.stdout)?);
    check_schemas(&document)?;
    let routes = [
        ("get", "/openapi.json", "getOpenApi"),
        ("get", "/map.json", "getMap"),
        ("get", "/problems.json", "getProblems"),
        ("get", "/api/architecture", "getArchitecture"),
        ("get", "/api/descriptions/{name}", "getDescription"),
        ("get", "/api/logs", "listLogs"),
        ("get", "/api/catalog", "getCatalog"),
        ("get", "/api/catalog/{kind}/{id}", "getCatalogComparison"),
        ("put", "/api/catalog/{kind}/{id}", "putCatalogItem"),
        ("delete", "/api/catalog/{kind}/{id}", "deleteCatalogItem"),
        ("get", "/api/knowledge", "getKnowledge"),
        ("post", "/api/knowledge", "manageGraph"),
        ("post", "/api/knowledge/notes", "saveDesignNote"),
        ("post", "/api/knowledge/ontologies", "saveOntology"),
        ("patch", "/api/knowledge", "updateKnowledge"),
        ("get", "/api/flows", "getFlows"),
        ("post", "/api/flows", "saveFlow"),
        ("post", "/api/flows/{name}/runs", "runFlow"),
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
        ("get", "/api/templates/{id}", "getTemplateComparison"),
        ("put", "/api/templates/{id}", "putTemplate"),
        ("delete", "/api/templates/{id}", "deleteTemplate"),
        ("get", "/api/tools", "listTools"),
        ("post", "/api/tools/{name}", "callTool"),
        ("post", "/api/selections", "createSelection"),
        ("post", "/api/workflow-previews", "createWorkflowPreview"),
        ("get", "/api/runs", "listRuns"),
        ("get", "/api/runs/{id}", "getRun"),
        ("post", "/api/runs", "startRun"),
        ("delete", "/api/runs/{id}", "cancelRun"),
        ("get", "/api/runs/{id}/previews/{stage}", "previewRun"),
        ("get", "/api/assignments/{assignment}/brief", "runBrief"),
        ("get", "/api/assignments/{assignment}/instructions", "assignmentInstructions"),
        ("post", "/api/assignments/{assignment}/claims", "claimRun"),
        ("post", "/api/assignments/{assignment}/submissions", "submitRun"),
        ("post", "/api/assignments/{assignment}/consolidations", "consolidateRun"),
        ("post", "/api/assignments/{assignment}/approvals", "approveRun"),
        ("post", "/api/runs/{id}/applications", "applyRun"),
        ("post", "/api/runs/{id}/diffs", "runDiff"),
        ("post", "/api/outputs/{id}/pages", "runOutput"),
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
    ensure!(
        export.stdout == fs::read("ui/openapi.json")?,
        "UI contract is stale. From the repository root, run npm --prefix apps/stopslop/ui run contract"
    );
    Ok(())
}

fn check_schemas(document: &Value) -> Result<()> {
    let statuses = document["x-error-statuses"].as_object().context("missing error status map")?;
    let kinds: Vec<error::Kind> =
        serde_json::from_value(document["components"]["schemas"]["Kind"]["enum"].clone())?;
    assert_eq!(statuses.len(), kinds.len());
    for kind in kinds {
        assert_eq!(statuses[kind.as_str()], kind.http_status());
    }
    for (request, field) in [("Apply", "snapshot"), ("Approve", "digest"), ("Submit", "position")] {
        assert!(
            document["components"]["schemas"][request]["required"]
                .as_array()
                .context("missing required fields")?
                .iter()
                .any(|name| name == field)
        );
    }
    let schema = &document["components"]["schemas"]["Error"];
    assert!(schema["properties"]["reason"].is_object());
    assert!(schema["properties"].get("source").is_none());
    Ok(())
}

fn invalid_field(error: &Value, name: &str) {
    assert_eq!(error["kind"], "invalid_argument");
    let field = &error["details"]["fields"][0];
    assert_eq!(field["field"], name, "{error}");
    assert!(field["message"].as_str().is_some_and(|text| !text.is_empty()), "{error}");
}

fn empty_history(api: &Api<'_>) -> Result<()> {
    let definitions = api.ask("GET", "catalog", &Value::Null, 200)?;
    assert!(definitions.get("runs").is_none());
    assert_eq!(api.ask("GET", "runs", &Value::Null, 200)?, json!([]));
    assert_eq!(api.ask("GET", "runs/1", &Value::Null, 404)?["kind"], "not_found");
    for path in ["runs/abc", "runs/0", "runs/-1"] {
        invalid_field(&api.ask("GET", path, &Value::Null, 400)?, "id");
    }
    Ok(())
}

fn contracts(api: &Api<'_>) -> Result<()> {
    for name in ["workflow_approve", "workflow_apply"] {
        let unknown = api.ask("POST", &format!("tools/{name}"), &json!({}), 404)?;
        assert_eq!(unknown["kind"], "not_found");
    }
    let extra = json!({"name":"refactor","request":"Review the API","human":true});
    for path in ["runs", "tools/workflow_start"] {
        let error = api.ask("POST", path, &extra, 400)?;
        invalid_field(&error, "human");
    }
    let wrong = json!({"name":"refactor","request":{"private-key":"private-value"}});
    for path in ["runs", "tools/workflow_start"] {
        let error = api.ask("POST", path, &wrong, 400)?;
        invalid_field(&error, "request");
        assert_eq!(error["details"]["fields"][0]["message"], "expected string");
        assert!(!error.to_string().contains("private"));
    }
    // Each body is valid on its own. Assignment IDs must match as text, even with leading zeros.
    let handoff = json!({"decision":"accept","action":"reviewed","next":"finish"});
    for (route, field, body) in [
        ("runs/17/diffs", "run", json!({"run":18})),
        ("runs/17/applications", "run", json!({"run":18,"snapshot":"original"})),
        ("outputs/17/pages", "output", json!({"output":18})),
        ("assignments/017/claims", "assignment", json!({"assignment":"17","agent":"reader"})),
        ("assignments/017/submissions", "assignment", json!({"assignment":"17","position":1})),
        (
            "assignments/017/consolidations",
            "assignment",
            json!({"assignment":"17","reviews":{},"handoff":handoff}),
        ),
        ("assignments/017/approvals", "assignment", json!({"assignment":"17","digest":"review"})),
    ] {
        let error = api.ask("POST", route, &body, 400)?;
        invalid_field(&error, field);
        assert_eq!(error["message"], format!("{field} does not match path"), "{route}");
        assert_eq!(error["details"]["fields"][0]["message"], "must match the path", "{route}");
    }
    empty_history(api)
}

#[test]
fn ui_and_cli_share_the_workflow() -> Result<()> {
    let directory = repository("workflow-ui")?;
    let root = directory.path();
    workflow::Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    put_catalog(&api)?;
    catalog(&api, root)?;
    docs(&api, root)?;
    checkout(&api)?;
    contracts(&api)?;
    selections(&api, root)
}

fn checkout(api: &Api<'_>) -> Result<()> {
    let mut vocabulary = json!({"ontology":"circulation","revision":"new","definition":{
        "description":"Who borrows each book?",
        "construction":"Connect readers to books they borrow.",
        "types":{"Person":{"description":"A library member"},"Book":{"description":"A copy"}},
        "relations":[{"from":"Person","verb":"borrow","to":"Book"}]
    }});
    let saved = api.ask("POST", "knowledge/ontologies", &vocabulary, 200)?;
    let schema = tool(api, "ontology_read", &json!({"ontology":"circulation"}))?;
    assert_eq!(schema["revision"], saved["revision"]);
    assert_eq!(schema["graphs"], json!([]));
    let create = json!({"action":"create","name":"loans","ontology":"circulation",
        "purpose":"Track borrowed copies"});
    let graph = api.ask("POST", "knowledge", &create, 200)?;
    let quote = "The reader borrows the book at checkout.";
    let doc = json!({"id":"checkout","template":"process","files":[],
        "body":format!("# Checkout\n\n## Steps\n{quote}\n\n## Checks\nConfirm the loan.")});
    api.ask("PUT", "docs/checkout", &doc, 200)?;
    let source = json!({"document":"checkout","quote":quote});
    let edit = json!({"graph":"loans","revision":graph["revision"],
        "entities":{"Reader":{"type":"Person"},"Copy":{"type":"Book"}},
        "claims":[{"triple":{"subject":"Reader","predicate":"borrow","object":"Copy"},
            "source":source}]});
    let receipt = api.ask("PATCH", "knowledge", &edit, 200)?;
    vocabulary["revision"].clone_from(&schema["revision"]);
    vocabulary["definition"]["relations"][0]["verb"] = json!("return");
    let incompatible = api.ask("POST", "knowledge/ontologies", &vocabulary, 400)?;
    assert_eq!(incompatible["reason"], "invalid_design");
    vocabulary["definition"]["relations"][0]["verb"] = json!("borrow");
    vocabulary["definition"]["types"]["Book"]["description"] = json!("One physical copy");
    let revised = tool(api, "ontology_save", &vocabulary)?;
    assert_ne!(revised["revision"], schema["revision"]);
    checkout_flow(api, &source)?;
    let view = api.ask("GET", "knowledge?graph=loans", &Value::Null, 200)?;
    assert_eq!(view["ontology_revisions"]["circulation"], revised["revision"]);
    assert_eq!(view["revision"], receipt["revision"]);
    assert_eq!(view["graphs"], tool(api, "knowledge_graphs", &json!({}))?["graphs"]);
    assert_eq!(view["graph"]["ontology"], create["ontology"]);
    assert_eq!(view["graph"]["purpose"], create["purpose"]);
    assert_eq!(view["graph"]["entities"], edit["entities"]);
    assert!(view["graph"].get("flows").is_none());
    assert_eq!(view["notes"], json!([]));
    Ok(())
}

fn checkout_flow(api: &Api<'_>, source: &Value) -> Result<()> {
    let reader = json!({"graph":"loans","entity":"Reader"});
    let save = json!({"name":"checkout","revision":"new","source":source,"definition":{
        "description":"Borrow a book.","start":"borrow",
        "scenarios":{"normal":{}},"initial":{},
        "steps":{"borrow":{"node":reader,"exit":{"end":"Checked out"}}}
    }});
    let flow = api.ask("POST", "flows", &save, 200)?;
    let note = json!({"flow":"checkout","revision":flow["revision"],"text":"Confirm membership.",
        "target":{"step":{"flow":"checkout","step":"borrow"}}});
    let posted = api.ask("POST", "knowledge/notes", &note, 200)?;
    let library = api.ask("GET", "flows?name=checkout", &Value::Null, 200)?;
    assert_eq!(library, tool(api, "flows_read", &json!({"name":"checkout"}))?);
    let current = &library["current"];
    assert_eq!(current["revision"], posted["revision"]);
    assert_eq!(current["notes"][0]["id"], posted["note_id"]);
    assert_eq!(current["notes"][0]["author"], "user");
    assert_eq!(current["notes"][0]["node"], reader);
    let feedback = tool(api, "knowledge_notes", &json!({"flow":"checkout","author":"user"}))?;
    assert_eq!(feedback["notes"][0]["target"], note["target"]);
    assert_eq!(feedback["notes"][0]["text"], note["text"]);
    let path = "flows/checkout/runs";
    let stale = json!({"scenario":"normal","revision":flow["revision"]});
    assert_eq!(api.ask("POST", path, &stale, 409)?["reason"], "stale_revision");
    let run = json!({"inputs":{},"revision":current["revision"]});
    let trace = api.ask("POST", path, &run, 200)?;
    assert_eq!(trace["frames"][0]["node"], reader);
    assert_eq!(trace["outcome"], "Checked out");
    Ok(())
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

#[test]
fn process_documents_match_the_editor_examples() -> Result<()> {
    let directory = repository("document-sections")?;
    let root = directory.path();
    workflow::Project::init(root)?;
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

pub(super) fn cli(root: &Path, args: &[&str], input: Option<&str>, code: i32) -> Result<Value> {
    invoke(root, "workflow", args, input, code)
}

pub(super) fn invoke(
    root: &Path,
    family: &str,
    args: &[&str],
    input: Option<&str>,
    code: i32,
) -> Result<Value> {
    let mut command = Command::new(STOPSLOP);
    command.current_dir(root).args(["--json", family]).args(args);
    if let Some(value) = input {
        let (reader, mut writer) = std::io::pipe()?;
        writer.write_all(value.as_bytes())?;
        command.stdin(reader);
    }
    let output = command.output()?;
    assert_eq!(output.status.code(), Some(code), "{args:?} {output:?}");
    let bytes = if code == 0 {
        &output.stdout
    } else {
        assert!(output.stdout.is_empty());
        &output.stderr
    };
    Ok(serde_json::from_slice(bytes)?)
}

pub(super) fn direct_snapshot(stage: &Value) -> Result<&str> {
    assert_eq!(stage["status"], "complete");
    let assignments = stage["assignments"].as_array().context("missing assignments")?;
    assert_eq!(assignments.len(), 1);
    let group = &assignments[0];
    assert_eq!(group["role"], "group");
    assert_eq!(group["status"], "complete");
    assert_eq!(stage["snapshot"], group["snapshot"]);
    stage["snapshot"].as_str().context("missing stage snapshot")
}

fn report_workflow(api: &Api<'_>) -> Result<()> {
    let task = json!({
        "id":"audit/check","description":"Review the API","when":"Before release",
        "instructions":"Report compatibility.","skills":[],
        "done":"- **Deliverable** Compatibility report\n- **Check** Review the public names",
        "example":"- **Input** `api.py` exports charge\n- **Action** Compare exports\n- **Result** No removals",
        "outputs":{"report":{"type":"data","description":"API report","schema":{"type":"string"}}}
    });
    let flow = json!({"id":"audit","description":"Release audit","stages":[
        {"name":"review","groups":[{"name":"api","objective":"Review public names",
            "context":"report","tasks":["audit/check",{"task":"audit/check","as":"recheck"}],
            "publish":["recheck.report"]}]},
        {"name":"release","groups":[
            {"name":"clients","objective":"Check existing callers",
                "context":"report","tasks":["audit/check"]},
            {"name":"docs","objective":"Check documented examples",
                "context":"report","tasks":["audit/check"]}
        ]}
    ]});
    api.ask("PUT", "catalog/task/audit/check", &task, 200)?;
    api.ask("PUT", "catalog/workflow/audit", &flow, 200)?;
    Ok(())
}

fn claim_frozen_task(api: &Api<'_>, root: &Path, id: &str, group: &str) -> Result<Value> {
    api.ask("DELETE", "catalog/workflow/audit", &Value::Null, 200)?;
    api.ask("DELETE", "catalog/task/audit/check", &Value::Null, 200)?;
    let preview = cli(root, &["preview", id, "review"], None, 0)?;
    assert_eq!(preview["assignments"].as_array().context("preview tasks")?.len(), 2);
    assert_eq!(preview["assignments"][0]["task"]["id"], "audit/check");
    assert_eq!(preview["assignments"][1]["position"], 2);
    let brief = cli(root, &["claim", group, "reviewer"], None, 0)?;
    assert_eq!(brief, cli(root, &["brief", group], None, 0)?);
    assert_eq!(brief["task"], preview["assignments"][0]["task"]);
    assert!(brief["worktree"].is_null());
    Ok(brief)
}

#[test]
fn delegates_share_frozen_instructions_and_paged_evidence_across_cli_and_ui() -> Result<()> {
    let dir = repository("workflow-cli")?;
    let root = dir.path();
    workflow::Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    report_workflow(&api)?;
    let run = cli(root, &["start", "audit", "Review exports"], None, 0)?;
    let id = run["id"].to_string();
    assert_eq!(api.ask("GET", &format!("runs/{id}"), &Value::Null, 200)?, run);
    assert_eq!(cli(root, &["runs"], None, 0)?[0]["id"], run["id"]);
    assert_eq!(cli(root, &["forget", &id], None, 2)?["kind"], "failed_precondition");

    let group = run["stages"][0]["assignments"][0]["id"].as_str().context("missing group")?;
    let brief = claim_frozen_task(&api, root, &id, group)?;
    verify_report(&api, root, group, &brief["position"])?;
    let recheck = json!({"assignment":group,"position":2,"outputs":{"report":"Exports confirmed"}});
    let release = api.ask("POST", &format!("assignments/{group}/submissions"), &recheck, 200)?;
    assert_eq!(run["baseline"], direct_snapshot(&release["stages"][0])?);
    let complete = review_release(&api, root, &release)?;
    assert_eq!(complete["status"], "complete");
    assert_eq!(cli(root, &["status"], None, 0)?, complete);
    assert_eq!(cli(root, &["diff", &id, "--summary"], None, 0)?["text"], "");
    assert_eq!(cli(root, &["forget", &id], None, 0)?["forgotten"], run["id"]);
    assert_eq!(cli(root, &["runs"], None, 0)?, json!([]));
    let missing = cli(root, &["status", &id], None, 2)?;
    assert_eq!(missing, api.ask("GET", &format!("runs/{id}"), &Value::Null, 404)?);
    invalid_field(&cli(root, &["status", "0"], None, 2)?, "run");
    Ok(())
}

fn verify_report(api: &Api<'_>, root: &Path, group: &str, position: &Value) -> Result<()> {
    let report = "No public names removed";
    let accepted = submit_report(api, root, group, position, report)?;
    let stage = &accepted["stages"][0];
    assert_eq!(stage["assignments"].as_array().context("review group")?.len(), 1);
    assert_eq!(stage["assignments"][0]["status"], "active");
    assert!(stage["snapshot"].is_null());
    assert_eq!(accepted["stages"][1]["status"], "queued");
    let output = &stage["assignments"][0]["tasks"][0]["attempts"][0]["outputs"][0];
    check_report_pages(root, &output["id"].to_string(), report)?;

    let next = cli(root, &["brief", group], None, 0)?;
    assert_eq!(next["position"], 2);
    assert_eq!(next["inputs"], json!({"review.api.audit/check.report":output}));
    Ok(())
}

fn review_release(api: &Api<'_>, root: &Path, run: &Value) -> Result<Value> {
    let tasks = &run["stages"][0]["assignments"][0]["tasks"];
    let inputs = json!({"review.api.recheck.report":tasks[1]["attempts"][0]["outputs"][0]});
    let assignments = run["stages"][1]["assignments"].as_array().context("release groups")?;
    assert_eq!(assignments.len(), 3);
    let lead = &assignments[2];
    assert_eq!(lead["role"], "coordinator");
    assert_eq!(lead["status"], "waiting");
    let reports = [("Callers compatible", "waiting"), ("Examples current", "ready")];
    for (assignment, (report, status)) in assignments.iter().zip(reports) {
        let group = assignment["id"].as_str().context("release group")?;
        let agent = assignment["name"].as_str().context("group name")?;
        let brief = cli(root, &["claim", group, agent], None, 0)?;
        assert_eq!(brief["inputs"], inputs);
        let submit = json!({"assignment":group,"position":1,"outputs":{"report":report}});
        let saved = cli(root, &["submit"], Some(&submit.to_string()), 0)?;
        let stage = &saved["stages"][1];
        assert_eq!(stage["status"], "active");
        assert_eq!(stage["assignments"][2]["status"], status);
    }
    let coordinator = lead["id"].as_str().context("missing coordinator")?;
    cli(root, &["claim", coordinator, "editor"], None, 0)?;
    let mut handoff = json!({"assignment":coordinator,"reviews":{"clients":"Checked callers"},
        "handoff":{"decision":"Release","action":"Checked public names","next":"Ship"}});
    api.ask("POST", &format!("assignments/{coordinator}/consolidations"), &handoff, 400)?;
    handoff["reviews"]["docs"] = json!("Checked examples");
    fs::write(root.join("handoff.json"), serde_json::to_vec(&handoff)?)?;
    cli(root, &["consolidate", "handoff.json"], None, 0)
}

fn submit_report(
    api: &Api<'_>,
    root: &Path,
    group: &str,
    position: &Value,
    report: &str,
) -> Result<Value> {
    invalid_field(&cli(root, &["submit"], Some("{"), 2)?, "body");
    let wrong = json!({"assignment":group,"position":"private-value"});
    let invalid = cli(root, &["submit"], Some(&wrong.to_string()), 2)?;
    invalid_field(&invalid, "position");
    assert!(!invalid.to_string().contains("private-value"));
    let mut submit = json!({"assignment":group,"position":2,"outputs":{"report":report}});
    let stale = cli(root, &["submit", "-"], Some(&submit.to_string()), 2)?;
    assert_eq!(stale["kind"], "aborted");
    let path = format!("assignments/{group}/submissions");
    assert_eq!(api.ask("POST", &path, &submit, 409)?, stale);
    submit["position"].clone_from(position);
    cli(root, &["submit"], Some(&submit.to_string()), 0)
}

fn check_report_pages(root: &Path, output: &str, report: &str) -> Result<()> {
    let first = cli(root, &["output", output, "--limit", "6"], None, 0)?;
    let last = cli(root, &["output", output, "--offset", &first["next"].to_string()], None, 0)?;
    let joined = format!(
        "{}{}",
        first["text"].as_str().context("first page")?,
        last["text"].as_str().context("last page")?
    );
    assert_eq!(serde_json::from_str::<String>(&joined)?, report);
    assert!(last["next"].is_null());
    Ok(())
}

#[test]
fn owner_approval_cannot_be_piped_or_submitted_by_a_delegate() -> Result<()> {
    let dir = repository("owner-decision")?;
    let root = dir.path();
    workflow::Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let flow = json!({"id":"delivery","description":"Approve delivery","stages":[
        {"name":"decision","groups":[{"name":"owner","objective":"Decide on release",
            "context":"report","tasks":["design/approval"]}]}]});
    api.ask("PUT", "catalog/workflow/delivery", &flow, 200)?;
    let start = json!({"name":"delivery","request":"Ship"});
    let run = api.ask("POST", "runs", &start, 200)?;
    let id = run["id"].to_string();
    let group = run["stages"][0]["assignments"][0]["id"].as_str().context("missing group")?;
    let brief = cli(root, &["claim", group, "delegate"], None, 0)?;
    let digest = brief["approval"].as_str().context("missing approval digest")?;
    let before = cli(root, &["status", &id], None, 0)?;
    let forged = json!({"assignment":group,"position":1,"outputs":{"consent":{"digest":digest}}});
    assert_eq!(cli(root, &["submit"], Some(&forged.to_string()), 2)?["kind"], "permission_denied");
    assert_eq!(
        cli(root, &["approve", group, digest], Some("approve\n"), 2)?["kind"],
        "failed_precondition"
    );
    assert_eq!(cli(root, &["status", &id], None, 0)?, before);
    let approval = json!({"assignment":group,"digest":digest});
    let approved = api.ask("POST", &format!("assignments/{group}/approvals"), &approval, 200)?;
    assert_eq!(approved["status"], "complete");
    assert_eq!(run["baseline"], direct_snapshot(&approved["stages"][0])?);
    assert_eq!(approved, cli(root, &["status", &id], None, 0)?);
    assert_eq!(cli(root, &["forget", &id], None, 0)?["forgotten"], run["id"]);

    let pending = api.ask("POST", "runs", &start, 200)?;
    let pending_id = pending["id"].to_string();
    let cancel = cli(root, &["cancel", &pending_id], None, 0)?;
    assert_eq!(cancel["status"], "cancelled");
    assert_eq!(cancel["stages"][0]["assignments"][0]["status"], "cancelled");
    assert_eq!(cli(root, &["forget", &pending_id], None, 0)?["forgotten"], pending["id"]);
    assert_eq!(api.ask("GET", "runs", &Value::Null, 200)?, json!([]));
    Ok(())
}
