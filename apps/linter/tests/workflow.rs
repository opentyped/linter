//! The UI, its tools and the CLI share one project's catalog and approvals.

use std::{
    fs,
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};

const LINTER: &str = env!("CARGO_BIN_EXE_linter");

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.0.kill());
        drop(self.0.wait());
    }
}

struct Api<'a> {
    host: &'a str,
    origin: &'a str,
}

impl Api<'_> {
    fn ask(&self, method: &str, path: &str, data: &Value, status: u16) -> Result<Value> {
        let mut socket = TcpStream::connect(self.host)?;
        socket.set_read_timeout(Some(Duration::from_secs(15)))?;
        let body = if data.is_null() { String::new() } else { data.to_string() };
        // HTTP/1.0 keeps large catalog responses unchunked.
        write!(
            socket,
            "{method} /api/{path} HTTP/1.0\r\nHost: {}\r\nOrigin: {}\r\nConnection: close\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.host,
            self.origin,
            body.len()
        )?;
        let mut response = String::new();
        socket.read_to_string(&mut response)?;
        let (head, body) = response.split_once("\r\n\r\n").context("missing HTTP headers")?;
        let code = head.split_whitespace().nth(1).context("missing status")?.parse::<u16>()?;
        ensure!(code == status, "{method} {path}: expected {status}, got {code}: {body}");
        if status == 200 { Ok(serde_json::from_str(body)?) } else { Ok(json!(body)) }
    }

    fn has_skill(&self, skill: &Value) -> Result<bool> {
        let catalog = self.ask("GET", "catalog", &Value::Null, 200)?;
        Ok(catalog["skills"].as_array().context("missing skills")?.contains(skill))
    }
}

fn catalog(api: &Api<'_>, root: &Path) -> Result<()> {
    let tools = api.ask("GET", "tools", &Value::Null, 200)?;
    let tools = tools.as_array().context("missing tools")?;
    assert!(tools.iter().any(|tool| tool["name"] == "catalog_save"));
    let skill = json!({"id":"testing/example","body":"# Check the result"});
    let save = json!({"item":skill});
    let other = Api { host: api.host, origin: "https://elsewhere.example" };
    other.ask("POST", "tools/catalog_save", &save, 403)?;
    let override_dir = json!({"item":skill,"directory":root.canonicalize()?});
    let error = api.ask("POST", "tools/catalog_save", &override_dir, 400)?;
    assert!(error.as_str().is_some_and(|text| text.contains("directory")), "{error}");
    assert!(!api.has_skill(&skill)?);
    api.ask("POST", "catalog/skill", &save["item"], 400)?;
    api.ask("POST", "tools/catalog_save", &save, 200)?;
    assert!(api.has_skill(&skill)?);
    api.ask("DELETE", "catalog/skill/testing/example", &Value::Null, 200)?;
    assert!(!api.has_skill(&skill)?);
    Ok(())
}

fn setup(api: &Api<'_>, root: &Path) -> Result<()> {
    let spec = "layer \"core\" \"src\" { describe std \"Library\" }\n";
    let start = json!({"name":"start_new","request":"Set up a library"});
    let run = api.ask("POST", "run/start", &start, 200)?;
    let id = run["id"].as_i64().context("missing run id")?;
    let apply = json!({"run":id});
    for item in run["items"].as_array().context("missing checklist")? {
        let task = item["task"]["id"].as_str().context("missing task")?;
        let position = item["position"].as_u64().context("missing position")?;
        let note = if task == "design/specification" { spec } else { "Reviewed the fixture" };
        let mark = json!({"run":id,"position":position,"status":"done","note":note});
        match task {
            "design/approval" => {
                api.ask("POST", "tools/workflow_mark", &mark, 400)?;
                api.ask("POST", "run/apply", &apply, 400)?;
                let mut cli = Command::new(LINTER)
                    .arg("-C")
                    .arg(root)
                    .args(["workflow", "approve", &id.to_string(), &position.to_string()])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()?;
                cli.stdin.take().context("no approval input")?.write_all(b"approve\n")?;
                let output = cli.wait_with_output()?;
                ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            }
            "change/goal" => {
                api.ask("POST", "run/mark", &mark, 400)?;
                let body = "# Goal\nA library.\n## Principles\nStable API.\n## Not doing\nNo CLI.";
                let goal = json!({"id":"goal","template":"goal","files":[],"body":body});
                api.ask("POST", "tools/docs_save", &goal, 200)?;
                api.ask("POST", "run/mark", &mark, 200)?;
            }
            "change/specification" => {
                assert!(!root.join("arch/arch.spec").exists());
                api.ask("POST", "run/apply", &apply, 200)?;
                assert_eq!(fs::read_to_string(root.join("arch/arch.spec"))?, spec);
                let architecture = api.ask("GET", "architecture", &Value::Null, 200)?;
                assert_eq!(architecture["spec"], spec);
                assert_eq!(architecture["locked"], true);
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

#[test]
fn ui_and_cli_share_the_workflow() -> Result<()> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("workflow-ui");
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    git2::Repository::init(&root)?;
    workflow::Project::init(&root)?;
    workflow::Project::seed(&root)?;
    let mut server = Server(
        Command::new(LINTER)
            .arg("-C")
            .arg(&root)
            .args(["ui", "--port", "0"])
            .stdout(Stdio::piped())
            .spawn()?,
    );
    let stdout = server.0.stdout.take().context("no UI output")?;
    let origin = BufReader::new(stdout).lines().next().context("UI stopped")??;
    let host = origin.strip_prefix("http://").context("missing UI address")?;
    let api = Api { host, origin: &origin };
    catalog(&api, &root)?;
    setup(&api, &root)
}
