use std::{
    fmt::{self, Display, Formatter},
    io,
    path::{Component, Path, PathBuf},
    process::Command,
};

use spec::rule::Permission;

use crate::contract::process::{Host, Output};

/// What a rule may ask of the system's processes, for one check: to run a command in the
/// repository, as far as stopslop.spec lets it.
pub(crate) struct Process {
    root: PathBuf,
    permissions: Vec<Permission>,
    /// Those that let a command the rule asked for, run or not.
    used: Vec<Permission>,
}

impl Process {
    /// That of a rule that `permissions` let run commands in the repository at `root`.
    pub(crate) fn new(root: PathBuf, permissions: &[Permission]) -> Self {
        Self { root, permissions: permissions.to_vec(), used: Vec::new() }
    }

    /// The permissions that let a command the rule asked for.
    pub(crate) fn used(self) -> Vec<Permission> {
        self.used
    }

    /// Uses the first permission that lets `program` run with `args`; refuses when none does.
    fn permit(&mut self, program: &str, args: &[String]) -> Result<(), Refusal> {
        let Some(permission) = self.permissions.iter().find(|one| one.lets(program, args)) else {
            let words = [&[program.to_owned()], args].concat().join(" ");
            return Err(Refusal::NotLet(words));
        };
        self.used.push(permission.clone());
        Ok(())
    }
}

impl Host for Process {
    fn root(&mut self) -> String {
        self.root.display().to_string()
    }

    fn run(
        &mut self,
        program: String,
        args: Vec<String>,
        directory: String,
    ) -> Result<Output, String> {
        let ran = self.permit(&program, &args).and_then(|()| {
            let directory = self.root.join(inside(&directory)?);
            // A program with a `/` is a file of the repository.
            let program = if program.contains('/') {
                Program::find(inside(&program)?, &directory, &self.root)?
            } else {
                Program::System(program)
            };
            program.run(&args, &directory)
        });
        ran.map_err(|refusal| refusal.to_string())
    }
}

/// `path`, from a directory of the repository, where it stays in it: it goes down only.
fn inside(path: &str) -> Result<&str, Refusal> {
    let down = Path::new(path).components().all(|part| matches!(part, Component::Normal(_)));
    if down { Ok(path) } else { Err(Refusal::Outside(path.to_owned())) }
}

/// What a command runs.
enum Program {
    /// What the system runs by this name, which has no `/`.
    System(String),
    /// A file of the repository: the name it was asked by, and where it was found.
    Repository(String, PathBuf),
}

impl Program {
    /// The file of the repository at `name`, asked for in `directory` of the repository at
    /// `root`: looked for there, and in each directory above it to the root.
    fn find(name: &str, directory: &Path, root: &Path) -> Result<Self, Refusal> {
        let above = directory.ancestors().take_while(|above| above.starts_with(root));
        let found = above.map(|above| above.join(name)).find(|file| file.is_file());
        let file = found.ok_or_else(|| Refusal::NotFound(name.to_owned()))?;
        Ok(Self::Repository(name.to_owned(), file))
    }

    /// Runs it with `args` in `directory`: how it ended, and what it wrote, as text in which
    /// what is no text is replaced.
    fn run(&self, args: &[String], directory: &Path) -> Result<Output, Refusal> {
        let (name, mut command) = match self {
            Self::System(name) => (name, Command::new(name)),
            Self::Repository(name, file) => (name, Command::new(file)),
        };
        let output = command.args(args).current_dir(directory).output();
        let output = output.map_err(|error| Refusal::NotStarted(name.clone(), error))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Ok(Output {
            // Ended by a signal: no status.
            status: output.status.code().unwrap_or(-1),
            stdout: text(&output.stdout),
            stderr: text(&output.stderr),
        })
    }
}

/// Why a command a rule asks for does not run. The rule is told, and decides what to do.
#[derive(Debug)]
enum Refusal {
    /// The spec does not let the rule run these words.
    NotLet(String),
    /// A directory or a program is outside the repository.
    Outside(String),
    /// No program of the repository is at that path, in the directory or above it.
    NotFound(String),
    /// The program did not start.
    NotStarted(String, io::Error),
}

impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::NotLet(words) => write!(f, "the spec does not let this rule run `{words}`"),
            Self::Outside(path) => write!(f, "`{path}` is not in the repository"),
            Self::NotFound(program) => {
                write!(f, "there is no `{program}` in or above the directory")
            }
            Self::NotStarted(program, error) => write!(f, "running `{program}`: {error}"),
        }
    }
}
