use std::fmt;

use crate::Path;

/// A program to run, with its arguments, in a directory of the repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    program: String,
    args: Vec<String>,
    directory: Path,
}

impl Command {
    /// `program` with `args`, in `directory`. One with a `/` is a file of the repository, in `directory` or
    /// the nearest one above it.
    #[must_use]
    pub fn new(program: &str, args: &[&str], directory: &Path) -> Self {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        Self { program: program.to_owned(), args, directory: directory.clone() }
    }

    /// The program.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// Its arguments.
    #[must_use]
    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// Where it runs.
    #[must_use]
    pub const fn directory(&self) -> &Path {
        &self.directory
    }
}

/// The program and its arguments, as they are written in a shell.
impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(
            &[self.program.as_str()]
                .into_iter()
                .chain(self.args.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" "),
        )
    }
}
