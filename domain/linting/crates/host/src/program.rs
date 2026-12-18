use std::{
    path::{Component, Path, PathBuf},
    process::Command,
};

use crate::{bindings::opentyped::linter::process::Output, refusal::Refusal};

/// What a command runs: a file of the repository where its name has a `/`, else what the
/// system runs by that name.
pub(crate) struct Program {
    /// As the rule asked for it.
    name: String,
    file: PathBuf,
}

impl Program {
    /// The program `name` is, asked for in `directory` of the repository at `root`: one with a
    /// `/` is looked for there, and in each directory above it to the root.
    pub(crate) fn find(name: &str, directory: &Path, root: &Path) -> Result<Self, Refusal> {
        if !name.contains('/') {
            return Ok(Self { name: name.to_owned(), file: PathBuf::from(name) });
        }
        if !is_inside(name) {
            return Err(Refusal::Outside(name.to_owned()));
        }
        let above = directory.ancestors().take_while(|above| above.starts_with(root));
        let found = above.map(|above| above.join(name)).find(|file| file.is_file());
        let file = found.ok_or_else(|| Refusal::NotFound(name.to_owned()))?;
        Ok(Self { name: name.to_owned(), file })
    }

    /// Runs it with `args` in `directory`: how it ended, and what it wrote, as text in which
    /// what is no text is replaced.
    pub(crate) fn run(&self, args: &[String], directory: &Path) -> Result<Output, Refusal> {
        let output = Command::new(&self.file).args(args).current_dir(directory).output();
        let output = output.map_err(|error| Refusal::Failed(self.name.clone(), error))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Ok(Output {
            // Ended by a signal: no status.
            status: output.status.code().unwrap_or(-1),
            stdout: text(&output.stdout),
            stderr: text(&output.stderr),
        })
    }
}

/// Whether `path`, from a directory of the repository, stays in it: it goes down only.
pub(crate) fn is_inside(path: &str) -> bool {
    Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
}
