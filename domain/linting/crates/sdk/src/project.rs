//! What a rule is asked about.

use config::Config;

use crate::{
    Code, Command, Declaration, Exit, Languages, Manifest, Path, Place, Refusal, Root, Verdict,
    bindings::{
        self, Request,
        opentyped::linter::{code, process},
    },
    file::File,
    known::Known,
};

/// The repository a rule reads, by path.
#[derive(Debug, Default)]
pub struct Project {
    known: Known,
}

impl Project {
    /// The file at `path`, whether the rule is asked about it or not.
    #[must_use]
    pub const fn file<'a>(&'a self, path: &'a Path) -> File<'a> {
        File { path, known: &self.known }
    }

    /// Whether what the file at `one` declares could be in that at `other`: they are of one package, or both of
    /// none, and so of the one project there is; and where there are layers, in the same.
    #[must_use]
    pub fn joins(&self, one: &Path, other: &Path) -> bool {
        let home = |path: &Path| {
            let file = self.file(path);
            let place = file.places().pop().map(|place| place.instance);
            (place, file.package().map(|package| package.manifest))
        };
        home(one) == home(other)
    }

    /// What the file at `path` is as code.
    #[must_use]
    pub fn code(&self, path: &Path) -> Code {
        Code::new(path)
    }

    /// What is directly in `declaration`, and, of a type, what is written for it elsewhere: an `impl` and its
    /// methods, a method with a receiver.
    #[must_use]
    pub fn members(&self, declaration: &Declaration) -> Vec<Declaration> {
        let members = code::members(declaration.id.number());
        members.into_iter().map(Declaration::from).collect()
    }

    /// What the file at `path` says as a manifest.
    #[must_use]
    pub fn manifest(&self, path: &Path) -> Manifest {
        Manifest::new(path)
    }

    /// The languages of the project.
    #[must_use]
    pub fn languages(&self) -> Languages {
        Languages::told()
    }

    /// Runs `command`, when the spec lets this rule.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, command: Command) -> Result<Exit, Refusal> {
        let output = process::run(command.program(), command.args(), command.directory().text())?;
        Ok(Exit::new(command, output, Root::from(process::root())))
    }
}

/// Runs `check` on what the linter sent: what [`rule!`](crate::rule) exports.
///
/// # Errors
///
/// When the line cannot be checked.
#[doc(hidden)]
pub fn run(
    check: impl Fn(&Config, &Place, &Project) -> Verdict,
    request: Request,
) -> Result<Vec<bindings::Finding>, String> {
    Ok(judge(check, request)?.into_iter().map(bindings::Finding::from).collect())
}

/// What `check` answers for what the linter sent.
fn judge(check: impl Fn(&Config, &Place, &Project) -> Verdict, request: Request) -> Verdict {
    let config: Config =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = check(&config, &Place::from(request), &Project::default())?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    config.spent()?;
    Ok(found)
}
