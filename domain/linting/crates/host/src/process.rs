mod program;
mod refusal;

use std::path::{Component, Path, PathBuf};

use spec::rule::Permission;

use self::{program::Program, refusal::Refusal};
use crate::contract::opentyped::linter::process::{Host, Output};

/// What a rule may ask of the system's processes, for one check: to run a command in the
/// repository, as far as arch.spec lets it.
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
