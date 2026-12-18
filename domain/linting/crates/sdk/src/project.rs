//! What a rule is asked about.

use config::Config;

use crate::{
    Path, Place, Refusal, Verdict,
    bindings::{
        self, Request,
        opentyped::linter::{
            code::{self, Kind},
            process,
        },
    },
    file::File,
    known::Known,
    program::Output,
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

    /// `words`, kinds joined by `|`, when each is one that a language here has.
    ///
    /// # Errors
    ///
    /// With the first that is not: what asks for it is true of whatever is written.
    pub fn kinds(&self, words: String, place: &Place) -> Result<String, Refusal> {
        for word in words.split('|') {
            let kind = Kind::ALL.iter().find(|kind| kind.word() == word);
            let known = || Kind::ALL.iter().map(|kind| kind.word()).collect::<Vec<_>>().join(", ");
            let kind = kind.ok_or_else(|| format!("`{word}` is no kind: {}", known()))?;
            if !place.code.is_empty() && !code::is_spoken(*kind) {
                return Err(format!("no language here has a `{word}`").into());
            }
        }
        Ok(words)
    }

    /// Runs `program` in `directory`, a path from the root, when the spec lets this rule. One with a `/` is
    /// a file of the repository, in `directory` or the nearest one above it.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, program: &str, args: &[&str], directory: &Path) -> Result<Output, Refusal> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let process::Output { status, stdout, stderr } =
            process::run(program, &args, directory.text())?;
        Ok(Output { directory: directory.clone(), status, stdout, stderr })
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
