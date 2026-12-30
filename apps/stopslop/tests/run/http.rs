//! Real loopback UI with separate connection, Host and Origin controls.
use super::{STOPSLOP, background::Background, workflow::cli};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead as _, BufReader, Write as _},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

fn launch(root: &Path, args: &[&str]) -> Result<Background> {
    Background::start(Command::new(STOPSLOP).arg("-C").arg(root).arg("ui").args(args))
}

pub(super) struct Server {
    process: Background,
    origin: String,
}

impl Server {
    pub(super) fn start(root: &Path) -> Result<Self> {
        Self::read(launch(root, &[])?)
    }

    fn read(process: Background) -> Result<Self> {
        let origin = process.line()?;
        let port = origin.strip_prefix("http://localhost:").context("missing UI address")?;
        ensure!(port.parse::<u16>()? != 0, "invalid UI port");
        Ok(Self { process, origin })
    }

    pub(super) fn api(&self) -> Api<'_> {
        Api { base: &self.origin, origin: Some(&self.origin), host: None }
    }

    /// Send no Origin. Overriding Host must never change the loopback destination.
    pub(super) fn get(&self, path: &str, host: Option<&str>, status: u16) -> Result<Value> {
        Api { base: &self.origin, origin: None, host }.raw("GET", path, "", status)
    }
}

pub(super) struct Api<'a> {
    base: &'a str,
    host: Option<&'a str>,
    origin: Option<&'a str>,
}

impl Api<'_> {
    pub(super) fn foreign_origin(&self) -> Self {
        Self { origin: Some("https://elsewhere.example"), ..*self }
    }

    /// API-relative path. Null omits the request body.
    pub(super) fn ask(&self, method: &str, path: &str, data: &Value, status: u16) -> Result<Value> {
        self.send(method, &format!("/api/{path}"), data, status)
    }

    pub(super) fn send(
        &self,
        method: &str,
        path: &str,
        data: &Value,
        status: u16,
    ) -> Result<Value> {
        let body = if data.is_null() { String::new() } else { data.to_string() };
        self.raw(method, path, &body, status)
    }

    /// Absolute path and exact request bytes. All tested routes return JSON.
    pub(super) fn raw(&self, method: &str, path: &str, body: &str, status: u16) -> Result<Value> {
        // A rejected write can close immediately after the framed error response.
        let client = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(15)))
            .build()
            .new_agent();
        let mut request = ureq::http::Request::builder()
            .method(method)
            .uri(format!("{}{path}", self.base))
            .header("content-type", "application/json");
        if let Some(host) = self.host {
            request = request.header("host", host);
        }
        if let Some(origin) = self.origin {
            request = request.header("origin", origin);
        }
        let request = request.body(body)?;
        let context = || format!("{method} {path}");
        let mut response = client.run(request).with_context(context)?;
        let code = response.status().as_u16();
        let body = response.body_mut().read_to_string().with_context(context)?;
        ensure!(code == status, "{method} {path}: expected {status}, got {code}: {body}");
        let value: Value = serde_json::from_str(&body).with_context(context)?;
        if status >= 400 {
            assert_eq!(response.headers()["content-type"], "application/json");
            assert!(value["kind"].is_string() && value["message"].is_string(), "{body}");
        }
        Ok(value)
    }
}

#[test]
fn activity_logs_share_only_cli_and_ui_operation_metadata() -> Result<()> {
    let directory = super::repository("activity")?;
    let root = directory.path();
    workflow::Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let logs = || api.ask("GET", "logs?target=activity", &Value::Null, 200);
    assert_eq!(logs()?, json!({"logs":[],"next_cursor":null}));

    let started = cli(root, &["start", "start_new", "Private CLI request"], None, 0)?;
    let cli_id = started["id"].as_i64().context("missing CLI run id")?;
    let rejected = cli(root, &["apply", &cli_id.to_string(), "unreviewed"], None, 2)?;
    assert_eq!(rejected["kind"], "failed_precondition");

    let start = json!({"name":"refactor","request":"Private UI request"});
    let run = api.ask("POST", "runs", &start, 200)?;
    let ui_id = run["id"].as_i64().context("missing UI run id")?;
    assert_ne!(cli_id, ui_id);
    let apply = json!({"run":ui_id,"snapshot":run["baseline"]});
    let rejected = api.ask("POST", &format!("runs/{ui_id}/applications"), &apply, 422)?;
    assert_eq!(rejected["kind"], "failed_precondition");
    let group = started["stages"][0]["assignments"][0]["id"].as_str().context("interview")?;
    let claim = json!({"assignment":group,"agent":"Private agent"});
    api.ask("POST", &format!("assignments/{group}/claims"), &claim, 200)?;
    let stale = json!({"assignment":group,"position":2,"blocked":"Private note"});
    let failure = api.ask("POST", &format!("assignments/{group}/submissions"), &stale, 409)?;
    assert_eq!(failure["kind"], "aborted");

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut page = logs()?;
    while page["logs"][0]["fields"]["operation"] != "workflow_submit" {
        ensure!(Instant::now() < deadline, "timed out waiting for activity: {page}");
        std::thread::sleep(Duration::from_millis(10));
        page = logs()?;
    }
    assert_eq!(logs()?, page);
    assert!(!page.to_string().contains("Private"));
    let events = page["logs"].as_array().context("activity list")?;
    assert_eq!(events.len(), 6, "{page}");
    check_activity_fields(events, cli_id, ui_id, group)?;
    check_activity_cursors(&api, events, cli_id, group)
}

fn check_activity_cursors(api: &Api<'_>, events: &[Value], cli_id: i64, group: &str) -> Result<()> {
    let first = api.ask("GET", &format!("logs?assignment={group}&limit=1"), &Value::Null, 200)?;
    assert_eq!(first["logs"], json!([events[0]]));
    assert_eq!(first["next_cursor"], events[0]["id"]);
    let older = format!("logs?assignment={group}&before={}", first["next_cursor"]);
    assert_eq!(api.ask("GET", &older, &Value::Null, 200)?["logs"], json!([events[1]]));
    let recent = format!("logs?run={cli_id}&after={}", events[5]["id"]);
    let recent = api.ask("GET", &recent, &Value::Null, 200)?;
    assert_eq!(recent["logs"], json!([events[4], events[1]]));
    Ok(())
}

fn check_activity_fields(events: &[Value], cli_id: i64, ui_id: i64, group: &str) -> Result<()> {
    let expected = [
        ("ui", "workflow_submit", None, Some(group), Some("aborted")),
        ("ui", "workflow_claim", Some(cli_id), Some(group), None),
        ("ui", "workflow_apply", Some(ui_id), None, Some("failed_precondition")),
        ("ui", "workflow_start", Some(ui_id), None, None),
        ("cli", "workflow apply", Some(cli_id), None, Some("failed_precondition")),
        ("cli", "workflow start", Some(cli_id), None, None),
    ];
    for (event, (origin, operation, run, assignment, error)) in events.iter().zip(expected) {
        assert_eq!(event["run_id"], json!(run.map(|id| id.to_string())));
        assert_eq!(event["assignment_id"], json!(assignment));
        assert_eq!(event["target"], "activity");
        assert_eq!(event["level"], if error.is_some() { "error" } else { "info" });
        assert_eq!(event["message"], if error.is_some() { "Failed" } else { "Completed" });
        let mut fields = event["fields"].clone();
        let duration = fields.as_object_mut().context("event fields")?.remove("duration_ms");
        ensure!(
            duration.as_ref().and_then(Value::as_str).is_some_and(|s| s.parse::<u64>().is_ok())
        );
        let mut public = json!({"operation":operation,"origin":origin});
        if let Some(kind) = error {
            public["error_kind"] = json!(kind);
        }
        if operation == "workflow_submit" {
            public["position"] = json!("2");
        }
        assert_eq!(fields, public);
    }
    Ok(())
}

#[test]
fn openapi_describes_only_current_findings() -> Result<()> {
    let output = Command::new(STOPSLOP).arg("openapi").output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let document: Value = serde_json::from_slice(&output.stdout)?;
    let schemas = &document["components"]["schemas"];
    assert!(schemas.get("AcceptedProblem").is_none());
    for (name, field) in [("Report", "findings"), ("Architecture", "locked")] {
        let schema = &schemas[name];
        assert!(schema["properties"].get(field).is_some(), "{schema}");
        let required = schema["required"].as_array().context("missing required fields")?;
        for retired in ["known", "accepted"] {
            assert!(schema["properties"].get(retired).is_none(), "{schema}");
            assert!(!required.iter().any(|f| f == retired), "{schema}");
        }
    }
    Ok(())
}

#[test]
fn valid_json_does_not_excuse_a_truncated_response() -> Result<()> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let host = listener.local_addr()?.to_string();
    let server = std::thread::spawn(move || -> Result<()> {
        let (mut stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        for line in BufReader::new(&stream).lines() {
            if line?.is_empty() {
                break;
            }
        }
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\n{}")?;
        Ok(())
    });
    let api = Api { base: &format!("http://{host}"), host: None, origin: None };
    let response = api.raw("GET", "/truncated", "", 200);
    server.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))?;
    let error = response.err().context("accepted an incomplete HTTP response")?;
    ensure!(
        matches!(error.downcast_ref::<ureq::Error>(), Some(ureq::Error::Io(io)) if io.kind() == std::io::ErrorKind::UnexpectedEof),
        "expected a truncated body, got {error:#}"
    );
    Ok(())
}

#[test]
fn occupied_port_reports_recovery_without_replacing_the_listener() -> Result<()> {
    let directory = super::repository("occupied-port")?;
    let root = directory.path();
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port().to_string();
    for json in [false, true] {
        let mut command = Command::new(STOPSLOP);
        command.arg("-C").arg(root).args(["ui", "--port", &port]);
        if json {
            command.arg("--json");
        }
        let result = command.output()?;
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        let text = String::from_utf8(result.stderr)?;
        if json {
            let error: Value = serde_json::from_str(&text)?;
            assert_eq!(error["kind"], "unavailable");
        }
        ensure!(text.contains(&port) && text.contains("stopslop ui --port 0"), "{text}");
    }
    let server = Server::read(launch(root, &["--port", "0"])?)?;
    assert!(!server.origin.ends_with(&format!(":{port}")));
    Ok(())
}

fn record(root: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(root.join(".stopslop/local/ui.json"))?)?)
}

fn check_owner(root: &Path, server: &Server) -> Result<()> {
    let state = record(root)?;
    assert_eq!(state["pid"], server.process.id());
    assert_eq!(state["url"], server.origin);
    let port = state["port"].as_u64().context("missing numeric port")?;
    assert_eq!(server.origin, format!("http://localhost:{port}"));
    server.get("/openapi.json", None, 200)?;
    Ok(())
}

#[test]
fn default_ui_chooses_a_port_and_reuses_only_its_project() -> Result<()> {
    let first = super::repository("ui")?;
    let second = super::repository("ui")?;
    let one = Server::start(first.path())?;
    let two = Server::start(second.path())?;
    assert_ne!(one.origin, two.origin);
    for (root, owner) in [(first.path(), &one), (second.path(), &two)] {
        let mut duplicate = launch(root, &[])?;
        assert_eq!(duplicate.line()?, owner.origin);
        duplicate.expect_success()?;
        check_owner(root, owner)?;
    }
    Ok(())
}

#[test]
fn first_launch_honors_an_explicit_port() -> Result<()> {
    let directory = super::repository("explicit-port")?;
    let root = directory.path();
    let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port().to_string();
    let server = Server::read(launch(root, &["--port", &port])?)?;
    assert_eq!(server.origin, format!("http://localhost:{port}"));
    check_owner(root, &server)
}

#[test]
fn ui_replaces_a_stale_record_after_abrupt_exit() -> Result<()> {
    let directory = super::repository("stale-ui")?;
    let root = directory.path();
    let original = Server::start(root)?;
    check_owner(root, &original)?;
    let stale = record(root)?;
    drop(original);
    assert_eq!(record(root)?, stale);
    let replacement = Server::start(root)?;
    assert_ne!(stale["pid"], replacement.process.id());
    check_owner(root, &replacement)
}

#[test]
fn concurrent_launches_leave_one_ui_running() -> Result<()> {
    let directory = super::repository("concurrent-ui")?;
    let root = directory.path();
    // Spawn both before waiting for either address. Either child can win.
    let first = launch(root, &[])?;
    let second = launch(root, &[])?;
    let one = Server::read(first)?;
    let two = Server::read(second)?;
    assert_eq!(one.origin, two.origin);
    let (owner, mut duplicate) =
        if record(root)?["pid"] == one.process.id() { (one, two) } else { (two, one) };
    duplicate.process.expect_success()?;
    check_owner(root, &owner)
}

#[test]
fn ui_help_reports_automatic_port_by_default() -> Result<()> {
    let output = Command::new(STOPSLOP).args(["ui", "--help"]).output()?;
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout)?;
    let port = help.split_once("--port").context("missing --port help")?.1;
    ensure!(port.split("--").next().is_some_and(|text| text.contains("[default: 0]")), "{help}");
    Ok(())
}

#[test]
fn query_strings_are_limited_to_filtered_reads() -> Result<()> {
    let project = super::repository("query-routes")?;
    let root = project.path();
    workflow::Project::init(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    api.ask("GET", "logs?limit=1", &Value::Null, 200)?;
    api.ask("GET", "annotations?availability=active", &Value::Null, 200)?;
    for path in ["api/logs?limit=1", "api/annotations", "runs?limit=1", "catalog?kind=task"] {
        api.ask("GET", path, &Value::Null, 404)?;
    }
    let item = json!({"id":"review/check","body":"Review carefully"});
    let path = "catalog/skill/review/check";
    api.ask("PUT", path, &item, 200)?;
    let query = format!("{path}?ignored=1");
    api.ask("DELETE", &query, &Value::Null, 404)?;
    api.ask("PUT", &query, &json!({"id":"review/check","body":"Replaced"}), 404)?;
    api.ask("POST", "runs?limit=1", &json!({"name":"start_new","request":"Launch"}), 404)?;
    assert_eq!(api.ask("GET", "runs", &Value::Null, 200)?, json!([]));
    assert_eq!(api.ask("GET", path, &Value::Null, 200)?["current"], item);
    Ok(())
}
