mod program;
mod refusal;

use std::path::{Component, Path, PathBuf};

use spec::Command;

use self::{program::Program, refusal::Refusal};
use crate::guest::bindings::opentyped::linter::process::{Host, Output};

/// Where the commands of one check run: in the repository, as far as arch.spec lets its rule.
pub(crate) struct Shell {
    root: PathBuf,
    permissions: Vec<Command>,
    /// Those that let a command the rule asked for, run or not.
    used: Vec<Command>,
}

impl Shell {
    /// That of a rule that `permissions` let run commands in the repository at `root`.
    pub(crate) fn new(root: PathBuf, permissions: &[Command]) -> Self {
        Self { root, permissions: permissions.to_vec(), used: Vec::new() }
    }

    /// The permissions that let a command the rule asked for.
    pub(crate) fn used(self) -> Vec<Command> {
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

    /// `program` asked for in `directory`, both from the root, where both stay in the
    /// repository: a program with a `/` is a file of it.
    fn find(&self, program: &str, directory: &str) -> Result<(Program, PathBuf), Refusal> {
        let directory = self.root.join(inside(directory)?);
        if program.contains('/') {
            inside(program)?;
        }
        Ok((Program::find(program, &directory, &self.root)?, directory))
    }
}

impl Host for Shell {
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
            let (program, directory) = self.find(&program, &directory)?;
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
