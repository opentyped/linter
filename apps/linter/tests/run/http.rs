//! Real loopback UI with separate connection, Host and Origin controls.
use super::{LINTER, background::Background};
use anyhow::{Context as _, Result, ensure};
use serde_json::Value;
use std::{
    io::{BufRead as _, BufReader, Write as _},
    path::Path,
    process::Command,
    time::Duration,
};

pub(super) struct Server {
    _process: Background,
    origin: String,
}

impl Server {
    pub(super) fn start(root: &Path) -> Result<Self> {
        let process = Background::start(
            Command::new(LINTER).arg("-C").arg(root).args(["ui", "--port", "0"]),
        )?;
        let origin = process.line()?;
        let port = origin.strip_prefix("http://localhost:").context("missing UI address")?;
        ensure!(port.parse::<u16>()? != 0, "invalid UI port");
        Ok(Self { _process: process, origin })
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
        let mut command = Command::new(LINTER);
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
        ensure!(text.contains(&port) && text.contains("linter ui --port 0"), "{text}");
    }
    let server = Server::start(root)?;
    assert!(!server.origin.ends_with(&format!(":{port}")));
    Ok(())
}
