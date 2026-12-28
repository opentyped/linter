//! Bound waits for long-running CLI commands and reap them even on assertion failure.
use anyhow::{Context as _, Result};
use std::{
    io::{self, BufRead as _, BufReader},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

pub(super) struct Background {
    child: Child,
    lines: Receiver<io::Result<String>>,
}

impl Background {
    pub(super) fn start(command: &mut Command) -> Result<Self> {
        let (sender, lines) = mpsc::channel();
        let child = command.stdout(Stdio::piped()).spawn()?;
        let mut running = Self { child, lines };
        let stdout = running.child.stdout.take().context("missing child stdout")?;
        thread::Builder::new().spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if sender.send(line).is_err() {
                    break;
                }
            }
        })?;
        Ok(running)
    }

    pub(super) fn line(&self) -> Result<String> {
        self.lines
            .recv_timeout(Duration::from_secs(15))
            .context("waiting for child stdout")?
            .context("reading child stdout")
    }

    pub(super) fn id(&self) -> u32 {
        self.child.id()
    }

    pub(super) fn expect_success(&mut self) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while self.running()? {
            anyhow::ensure!(Instant::now() < deadline, "child {} did not exit", self.id());
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(self.child.wait()?.code(), Some(0));
        Ok(())
    }

    pub(super) fn running(&mut self) -> io::Result<bool> {
        Ok(self.child.try_wait()?.is_none())
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

#[test]
fn early_exit_closes_the_output_channel() -> Result<()> {
    let child = Background::start(Command::new("sh").args(["-c", "exit 0"]))?;
    let error = child.line().err().context("expected EOF")?;
    assert_eq!(error.downcast_ref(), Some(&mpsc::RecvTimeoutError::Disconnected));
    Ok(())
}
