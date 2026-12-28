//! One loopback UI per project for the lifetime of this MCP connection.
use error::{Error, Result};
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    env::current_exe,
    io::{BufRead as _, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{Mutex, PoisonError, mpsc},
    time::Duration,
};
use toolbox::{Tool, Toolbox};

pub(crate) const START: &str = "ui_start";

pub(crate) fn tool() -> Tool {
    Tool::without_arguments(
        START,
        "Start or reuse this project's local UI. Share its URL with the user. It closes when this MCP session ends.",
    )
}

#[derive(Default)]
pub(crate) struct Sessions(Mutex<HashMap<PathBuf, Ui>>);

impl Sessions {
    pub(crate) fn start(
        &self,
        toolbox: &Toolbox,
        mut arguments: Map<String, Value>,
    ) -> Result<String> {
        let directory = toolbox.directory(&mut arguments)?;
        if let Some(key) = arguments.keys().next() {
            return Err(Error::invalid_argument(format!("unknown argument `{key}`")));
        }
        let root = workflow::root(&directory)?;
        self.open(root)
    }

    fn open(&self, root: PathBuf) -> Result<String> {
        let mut sessions = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        sessions.retain(|_, ui| running(&mut ui.child));
        if let Some(ui) = sessions.get(&root) {
            return Ok(ui.reply());
        }
        let ui = Ui::launch(&root)?;
        let reply = ui.reply();
        if ui.pid == ui.child.id() {
            sessions.insert(root, ui);
        }
        drop(sessions);
        Ok(reply)
    }
}

struct Ui {
    child: Child,
    url: String,
    pid: u32,
}

impl Ui {
    fn launch(root: &Path) -> Result<Self> {
        let mut child = launch_server(root)?;
        let result = address(&mut child);
        match result {
            Ok((url, pid)) => Ok(Self { child, url, pid }),
            Err(error) => {
                stop(&mut child);
                Err(error)
            }
        }
    }

    fn reply(&self) -> String {
        json!({"url": self.url,"pid": self.pid}).to_string()
    }
}

fn launch_server(root: &Path) -> Result<Child> {
    let executable = current_exe().map_err(unavailable)?.with_file_name("stopslop");
    // stopslop:allow confine -- MCP starts only the adjacent stopslop with fixed UI arguments
    std::process::Command::new(executable)
        .arg("-C")
        .arg(root)
        .args(["ui", "--json", "--managed"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(unavailable)
}

fn unavailable(cause: std::io::Error) -> Error {
    Error::unavailable("install matching stopslop and mcp binaries together to start the UI")
        .caused_by(cause)
}

fn address(child: &mut Child) -> Result<(String, u32)> {
    let output = child.stdout.take().ok_or_else(|| Error::internal("missing UI output"))?;
    let (sender, receiver) = mpsc::channel();
    tokio::task::spawn_blocking(move || {
        drop(sender.send(handshake(output)));
    });
    let Ok(Some(url)) = receiver.recv_timeout(Duration::from_secs(10)) else {
        return Err(Error::unavailable("the local UI did not start"));
    };
    let data: Value = serde_json::from_str(&url)
        .map_err(|cause| Error::unavailable("invalid UI startup record").caused_by(cause))?;
    let pid = data["pid"]
        .as_u64()
        .and_then(|p| u32::try_from(p).ok())
        .filter(|p| *p > 0)
        .ok_or_else(|| Error::unavailable("missing UI pid"))?;
    if pid == child.id() && !running(child) {
        return Err(Error::unavailable("the local UI exited during startup"));
    }
    Ok((validate(data["url"].as_str().unwrap_or_default().to_owned())?, pid))
}

fn running(child: &mut Child) -> bool {
    matches!(child.try_wait(), Ok(None))
}

fn handshake(output: impl Read) -> Option<String> {
    let mut line = String::new();
    BufReader::new(output.take(256)).read_line(&mut line).ok()?;
    if line.pop()? != '\n' {
        return None;
    }
    if line.ends_with('\r') {
        line.pop();
    }
    Some(line)
}

fn validate(url: String) -> Result<String> {
    if !url
        .strip_prefix("http://localhost:")
        .is_some_and(|port| port.parse::<u16>().is_ok_and(|n| n != 0))
    {
        return Err(Error::unavailable("invalid local UI address"));
    }
    Ok(url)
}

fn stop(child: &mut Child) {
    drop(child.kill());
    drop(child.wait());
}

impl Drop for Ui {
    fn drop(&mut self) {
        // wait closes the owned stdin pipe, giving the managed server EOF.
        drop(self.child.wait());
    }
}

#[cfg(test)]
mod tests {
    use super::{handshake, running};
    use std::process::{Command, Stdio};

    #[test]
    fn handshake_requires_a_complete_first_line() {
        let url = "http://localhost:4600";
        for ending in ["\n", "\r\n"] {
            assert_eq!(handshake(format!("{url}{ending}more").as_bytes()).as_deref(), Some(url));
        }
        assert_eq!(handshake(url.as_bytes()), None);
        assert_eq!(handshake(format!("{}\n", "x".repeat(256)).as_bytes()), None);
    }

    #[test]
    fn exited_child_is_not_running() -> std::io::Result<()> {
        let mut child =
            Command::new(std::env::current_exe()?).arg("--list").stdout(Stdio::null()).spawn()?;
        child.wait()?;
        assert!(!running(&mut child));
        Ok(())
    }
}
