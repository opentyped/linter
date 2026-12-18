use std::path::PathBuf;

use crate::{
    bindings::opentyped::linter::process::{Host, Output},
    permission::Permission,
    program::{Program, is_inside},
    refusal::Refusal,
};

/// Where the commands of one check run: in the repository, as far as arch.spec lets its rule.
pub(crate) struct Shell {
    root: PathBuf,
    permissions: Vec<Permission>,
    /// Those that let a command the rule asked for, run or not.
    used: Vec<Permission>,
}

impl Shell {
    /// That of a rule that `permissions` let run commands in the repository at `root`.
    pub(crate) fn new(root: PathBuf, permissions: &[String]) -> Self {
        let permissions = permissions.iter().map(|words| Permission::from(words.as_str()));
        Self { root, permissions: permissions.collect(), used: Vec::new() }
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

    /// `directory` of the repository, from the root, where it stays in it.
    fn directory(&self, directory: &str) -> Result<PathBuf, Refusal> {
        if !is_inside(directory) {
            return Err(Refusal::Outside(directory.to_owned()));
        }
        Ok(self.root.join(directory))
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
            let directory = self.directory(&directory)?;
            Program::find(&program, &directory, &self.root)?.run(&args, &directory)
        });
        ran.map_err(|refusal| refusal.to_string())
    }
}
