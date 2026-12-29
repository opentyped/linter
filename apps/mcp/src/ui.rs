//! One loopback UI per project for the lifetime of this MCP connection.
use error::{Error, Result};
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    env::current_exe,
    io::{BufRead as _, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{Arc, Mutex, PoisonError, mpsc},
    time::Duration,
};
use toolbox::{Tool, Toolbox};

pub(crate) use toolbox::UI_START as START;

pub(crate) fn tool() -> Tool {
    Tool::without_arguments(
        START,
        "Start or reuse this project's local UI. Share its URL with the user. An MCP-launched UI closes when its original session ends.",
    )
}

type Session = Arc<Mutex<Option<Ui>>>;

#[derive(Default)]
pub(crate) struct Sessions(Mutex<HashMap<PathBuf, Session>>);

impl Sessions {
    pub(crate) fn start(
        &self,
        toolbox: &Toolbox,
        mut arguments: Map<String, Value>,
    ) -> Result<String> {
        let directory = toolbox.directory(&mut arguments)?;
        if let Some(key) = arguments.keys().next() {
            return Err(toolbox::unknown_field(key, Some(START)));
        }
        toolbox.journal.record(&directory, START, |_| self.open(&workflow::root(&directory)?))
    }

    fn session(&self, root: &Path) -> Session {
        let mut sessions = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let current = Arc::clone(sessions.entry(root.to_owned()).or_default());
        // Only prune idle projects. A caller may still be waiting for its project lock.
        sessions.retain(|_, session| {
            let Some(slot) = Arc::get_mut(session) else { return true };
            let owned = slot.get_mut().unwrap_or_else(PoisonError::into_inner);
            owned.as_mut().is_some_and(Ui::running)
        });
        current
    }

    fn open(&self, root: &Path) -> Result<String> {
        let session = self.session(root);
        let mut owned = session.lock().unwrap_or_else(PoisonError::into_inner);
        drop(owned.take_if(|ui| !ui.running()));
        if let Some(ui) = owned.as_ref() {
            return Ok(ui.reply());
        }
        let ui = Ui::launch(root)?;
        let reply = ui.reply();
        if ui.pid == ui.child.id() {
            *owned = Some(ui);
        }
        drop(owned);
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

    fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn reply(&self) -> String {
        json!({"url": self.url,"pid": self.pid}).to_string()
    }
}

fn launch_server(root: &Path) -> Result<Child> {
    let executable = current_exe()
        .map_err(|cause| Error::unavailable("cannot locate the MCP executable").caused_by(cause))?
        .with_file_name("stopslop");
    // stopslop:allow confine -- MCP starts only the adjacent stopslop with fixed UI arguments
    std::process::Command::new(executable)
        .arg("-C")
        .arg(root)
        .args(["ui", "--json", "--managed"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|cause| {
            Error::unavailable("cannot start the adjacent stopslop UI executable").caused_by(cause)
        })
}

fn address(child: &mut Child) -> Result<(String, u32)> {
    let output = child.stdout.take().ok_or_else(|| Error::internal("missing UI output"))?;
    let (sender, receiver) = mpsc::channel();
    tokio::task::spawn_blocking(move || {
        drop(sender.send(handshake(output)));
    });
    let Ok(Some(line)) = receiver.recv_timeout(Duration::from_secs(10)) else {
        return Err(Error::unavailable("the local UI did not start"));
    };
    let invalid = || Error::unavailable("invalid UI startup record");
    let record: Value = serde_json::from_str(&line).map_err(|cause| invalid().caused_by(cause))?;
    if record.get("kind").is_some() {
        let error: Error =
            serde_json::from_str(&line).map_err(|cause| invalid().caused_by(cause))?;
        // Reject mixed records and fields the public error decoder would silently ignore.
        if error.message.trim().is_empty() || json!(error) != record {
            return Err(invalid());
        }
        return Err(error);
    }
    let pid = record["pid"]
        .as_u64()
        .and_then(|p| u32::try_from(p).ok())
        .filter(|p| *p > 0)
        .ok_or_else(invalid)?;
    if pid == child.id() && !matches!(child.try_wait(), Ok(None)) {
        return Err(Error::unavailable("the local UI exited during startup"));
    }
    Ok((validate(record["url"].as_str().unwrap_or_default().to_owned())?, pid))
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
    use super::handshake;

    #[test]
    fn handshake_requires_a_complete_first_line() {
        let url = "http://localhost:4600";
        for ending in ["\n", "\r\n"] {
            assert_eq!(handshake(format!("{url}{ending}more").as_bytes()).as_deref(), Some(url));
        }
        assert_eq!(handshake(url.as_bytes()), None);
        assert_eq!(handshake(format!("{}\n", "x".repeat(256)).as_bytes()), None);
    }
}
