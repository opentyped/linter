//! What a rule may have run, run.

use std::{
    path::{Component, Path, PathBuf},
    process::Command,
    sync::Arc,
};

use crate::{
    bindings::opentyped::linter::process::{Host, Output},
    project::Project,
};

/// The programs a spec lets a rule run.
pub(crate) struct Processes {
    pub(crate) project: Arc<Project>,
    /// The commands: a program, and what its arguments start with.
    pub(crate) run: Vec<String>,
    /// Those of them it asked for.
    pub(crate) ran: Vec<String>,
}

impl Host for Processes {
    fn root(&mut self) -> String {
        self.project.root.display().to_string()
    }

    fn run(
        &mut self,
        program: String,
        args: Vec<String>,
        directory: String,
    ) -> Result<Output, String> {
        let Some(command) = self.run.iter().find(|command| starts(command, &program, &args)) else {
            let all = [std::slice::from_ref(&program), &args].concat().join(" ");
            return Err(format!("the spec does not let this rule run `{all}`"));
        };
        self.ran.push(command.clone());
        let inside = |path: &str| {
            Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
        };
        if !inside(&directory) {
            return Err(format!("`{directory}` is not in the repository"));
        }
        let root = &self.project.root;
        let directory = root.join(directory);
        let file = if program.contains('/') {
            if !inside(&program) {
                return Err(format!("`{program}` is not in the repository"));
            }
            let above = directory.ancestors().take_while(|above| above.starts_with(root));
            let found = above.map(|above| above.join(&program)).find(|file| file.is_file());
            found.ok_or_else(|| format!("there is no `{program}` in or above the directory"))?
        } else {
            PathBuf::from(&program)
        };
        let output = Command::new(file).args(args).current_dir(directory).output();
        let output = output.map_err(|error| format!("running `{program}`: {error}"))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Ok(Output {
            // Ended by a signal: no status.
            status: output.status.code().unwrap_or(-1),
            stdout: text(&output.stdout),
            stderr: text(&output.stderr),
        })
    }
}

/// Whether `program` with `args` is `command`, or that with more after it.
fn starts(command: &str, program: &str, args: &[String]) -> bool {
    let mut given = std::iter::once(program).chain(args.iter().map(String::as_str));
    command.split_whitespace().all(|word| given.next() == Some(word))
}
