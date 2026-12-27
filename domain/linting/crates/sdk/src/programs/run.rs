use super::{Command, root::Root};
use crate::{Finding, Path, contract::process::Output};

/// A program that ran: what ran, how it ended, and what it printed.
#[derive(Clone, Debug)]
pub struct Run {
    /// What ran.
    pub command: Command,
    /// What it ended with, 0 being well: none when a signal ended it.
    pub status: Option<i32>,
    /// What it printed.
    pub printed: String,
    /// What it complained of.
    complained: String,
    root: Root,
}

impl Run {
    /// The run of `command`, as the linter tells its `output`; what it prints is read against `root`.
    pub(crate) fn new(command: Command, output: Output, root: Root) -> Self {
        let Output { status, stdout: printed, stderr: complained } = output;
        // The linter has no status for a run a signal ended, and says -1, which no program ends with.
        let status = Some(status).filter(|status| *status != -1);
        Self { command, status, printed, complained, root }
    }

    /// Whether it ended with a status other than 0, or by a signal.
    #[must_use]
    pub fn failed(&self) -> bool {
        self.status != Some(0)
    }

    /// `printed`, a path it printed, from the root.
    #[must_use]
    pub fn locate(&self, printed: &str) -> Path {
        self.root.locate(printed, self.command.directory())
    }

    /// Status 0 requires empty stdout. Status 1 requires one or more known files,
    /// one per nonempty stdout line. Preserve spaces and duplicates. Pass the original
    /// line to `fix`, which supplies the quoted command. Any unknown file, signal or
    /// inconsistent exit replaces the whole list with one failure using stderr first.
    #[must_use]
    pub fn unformatted(&self, files: &[Path], fix: impl Fn(&str) -> String) -> Vec<Finding> {
        if self.status == Some(0) && self.printed.trim().is_empty() {
            return Vec::new();
        }
        if self.status != Some(1) || self.printed.trim().is_empty() {
            return vec![self.failure()];
        }
        let known: std::collections::BTreeSet<_> = files.iter().collect();
        let mut found = Vec::new();
        for line in self.printed.lines().filter(|line| !line.is_empty()) {
            let path = self.locate(line.trim_start_matches("./"));
            if !known.contains(&path) {
                return vec![self.failure()];
            }
            found.push(Finding::unformatted(&path, fix(line)));
        }
        found
    }

    /// That it did not work: what it was to find is not known, so it must not pass.
    #[must_use]
    pub fn failure(&self) -> Finding {
        const ENOUGH: usize = 20;
        let told = if self.complained.trim().is_empty() { &self.printed } else { &self.complained };
        let told = told.trim().lines().take(ENOUGH).collect::<Vec<_>>().join("\n");
        let ended = match self.status {
            Some(0) => "returned an invalid report despite status 0".to_owned(),
            Some(status) => format!("ended with status {status}"),
            None => "was ended by a signal".to_owned(),
        };
        let message = format!("`{}` {ended}:\n{told}", self.command);
        Finding::at(self.command.directory(), None, message)
    }
}

#[cfg(test)]
mod tests {
    use super::Run;
    use crate::{
        Finding, Path,
        contract::process::Output,
        programs::{Command, root::Root},
    };

    /// A run of `tool` in `app` that ended with `status`, having complained of `complained`.
    fn ended(status: i32, complained: &str) -> Run {
        let command = Command::new("tool", &["--check"], &Path::from("app"));
        let output = Output { status, stdout: String::new(), stderr: complained.to_owned() };
        Run::new(command, output, Root::from("/repo".to_owned()))
    }

    #[test]
    fn a_failure_says_how_it_ended() {
        let failed = ended(2, "no such file");
        let said = "`tool --check` ended with status 2:\nno such file";
        assert_eq!(failed.failure(), Finding::at(&Path::from("app"), None, said));
        assert!(failed.failed() && !ended(0, "").failed());
    }

    #[test]
    fn formatters_must_list_known_files_on_a_difference_exit() {
        let path = Path::from("app/a b");
        let files = std::slice::from_ref(&path);
        let fix = |_: &str| "fix".to_owned();
        let mut run = ended(1, "unavailable");
        assert_eq!(run.unformatted(files, fix), [run.failure()]);
        run.printed = "./a b\n".to_owned();
        assert_eq!(run.unformatted(files, fix), [Finding::unformatted(&path, "fix")]);
        run.printed.push_str("unknown");
        assert_eq!(run.unformatted(files, fix), [run.failure()]);
        run.printed = "/repo/app/a b".to_owned();
        for status in [None, Some(2), Some(0)] {
            run.status = status;
            assert_eq!(run.unformatted(files, fix), [run.failure()]);
        }
        assert!(ended(0, "").unformatted(files, fix).is_empty());
    }

    #[test]
    fn a_signal_leaves_no_status() {
        let killed = ended(-1, "");
        assert_eq!(killed.status, None);
        let said = "`tool --check` was ended by a signal:\n";
        assert_eq!(killed.failure(), Finding::at(&Path::from("app"), None, said));
    }
}
