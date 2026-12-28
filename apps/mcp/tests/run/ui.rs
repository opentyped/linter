//! The MCP session owns the local UI process.
use super::{Agent, made};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use std::{
    io::{ErrorKind, Read as _, Write as _},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};

#[test]
fn fixed_repository_starts_one_ui_until_disconnect() -> Result<()> {
    let place = made("ui-fixed")?;
    let mut agent = Agent::at(&place)?;
    agent.refused("ui_start", &json!({"directory":place}), "directory")?;
    agent.refused("ui_start", &json!({"port":0}), "port")?;
    check_session(agent, &json!({}))
}

#[test]
fn second_mcp_reuses_the_ui_until_its_owner_disconnects() -> Result<()> {
    let place = made("ui-shared")?;
    let mut owner = Agent::at(&place)?;
    let args = json!({});
    let reply = owner.reply("ui_start", &args)?;
    let address = ui_address(&reply)?;
    let mut second = Agent::at(&place)?;
    ensure!(owner.program.id() != second.program.id());
    let reused = second.reply("ui_start", &args)?;
    disconnect(second)?;
    let result = check_ui(&mut owner, &args, &reply, address);
    disconnect(owner)?;
    result?;
    ensure!(reused == reply, "expected {reply}, got {reused}");
    wait_for_shutdown(address)
}

#[test]
fn anywhere_requires_a_directory_to_start_the_ui() -> Result<()> {
    let mut agent = Agent::start(Command::new(env!("CARGO_BIN_EXE_mcp")).arg("--anywhere"))?;
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("no tools")?;
    let ui = tools.iter().find(|tool| tool["name"] == "ui_start").context("no ui_start")?;
    let schema = &ui["inputSchema"];
    assert_eq!(schema["required"], json!(["directory"]));
    assert_eq!(schema["properties"]["directory"]["type"], "string");
    agent.refused("ui_start", &json!({}), "directory")?;
    agent.refused("ui_start", &json!({"directory":42}), "directory")?;
    check_session(agent, &json!({"directory":made("ui-anywhere")?}))
}

fn check_session(mut agent: Agent, args: &Value) -> Result<()> {
    let sibling = Path::new(env!("CARGO_BIN_EXE_mcp"))
        .with_file_name(format!("stopslop{}", std::env::consts::EXE_SUFFIX));
    ensure!(sibling.is_file(), "missing sibling binary {}", sibling.display());
    let reply = agent.reply("ui_start", args)?;
    let address = ui_address(&reply)?;
    let result = check_ui(&mut agent, args, &reply, address);
    disconnect(agent)?;
    result?;
    wait_for_shutdown(address)
}

fn ui_address(reply: &Value) -> Result<SocketAddr> {
    let url = reply["url"].as_str().context("missing UI URL")?;
    let port =
        url.strip_prefix("http://localhost:").context("expected localhost")?.parse::<u16>()?;
    Ok(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
}

fn disconnect(mut agent: Agent) -> Result<()> {
    drop(agent.program.stdin.take());
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = agent.program.try_wait()? {
            ensure!(status.success(), "MCP exited with {status}");
            return Ok(());
        }
        ensure!(Instant::now() < deadline, "MCP did not exit on EOF");
        sleep(Duration::from_millis(20));
    }
}

fn wait_for_shutdown(address: SocketAddr) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match TcpStream::connect_timeout(&address, Duration::from_millis(200)) {
            Err(error) if error.kind() == ErrorKind::ConnectionRefused => return Ok(()),
            Err(error) => return Err(error.into()),
            Ok(_) => ensure!(Instant::now() < deadline, "UI still listening at {address}"),
        }
        sleep(Duration::from_millis(20));
    }
}

fn check_ui(agent: &mut Agent, args: &Value, reply: &Value, address: SocketAddr) -> Result<()> {
    let port = address.port();
    let pid = reply["pid"].as_u64().context("missing UI pid")?;
    ensure!(pid > 0, "invalid UI pid");
    ensure!(*reply == json!({"url":format!("http://localhost:{port}"),"pid":pid}), "{reply}");
    let app = get(address, "/")?;
    ensure!(app.contains(r#"id="root""#) && app.contains("<script"), "missing UI app");
    ensure!(agent.reply("ui_start", args)? == *reply, "UI URL or pid changed");
    let document: Value = serde_json::from_str(&get(address, "/openapi.json")?)?;
    ensure!(document["openapi"].is_string() && document["info"]["title"] == "Stopslop");
    ensure!(document["paths"]["/openapi.json"]["get"].is_object());
    Ok(())
}

fn get(address: SocketAddr, path: &str) -> Result<String> {
    let timeout = Duration::from_secs(5);
    let mut stream = TcpStream::connect_timeout(&address, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    let port = address.port();
    write!(stream, "GET {path} HTTP/1.0\r\nHost: localhost:{port}\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let (headers, body) = response.split_once("\r\n\r\n").context("missing HTTP headers")?;
    ensure!(headers.split_whitespace().nth(1) == Some("200"), "{path}: {headers}");
    Ok(body.to_owned())
}
