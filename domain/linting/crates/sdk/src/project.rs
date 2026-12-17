//! What a rule is asked about.

use config::Config;

use crate::{
    bindings::{
        Finding, Request,
        opentyped::linter::{
            code::{self, Kind},
            process,
        },
    },
    file::File,
    finding::Result,
    known::Known,
    program::Output,
};

/// The part of a codebase that a rule is to hold to something.
#[derive(Debug)]
pub struct Project {
    /// Where in the spec the rule is.
    pub layer: Layer,
    files: Vec<String>,
    code: Vec<String>,
    /// The paths Git does not track yet.
    pub untracked: Vec<String>,
    known: Known,
}

/// The layer a rule is written in.
#[derive(Debug)]
pub struct Layer {
    /// It, after those around it, the outermost first; none at the top of the spec.
    pub names: Vec<String>,
    /// The layers beside it, itself among them, and those inside each: `runtime`, `runtime/host`.
    pub beside: Vec<String>,
    /// The layers inside it, or all of them, in the same way.
    pub within: Vec<String>,
    /// Every instance of it: directories or files. The root, whose path is empty, at the top.
    pub instances: Vec<String>,
}

impl From<Request> for Project {
    fn from(request: Request) -> Self {
        let Request { layers, beside, within, instances, files, sources, untracked, .. } = request;
        Self {
            layer: Layer { names: layers, beside, within, instances },
            files,
            code: sources,
            untracked,
            known: Known::default(),
        }
    }
}

impl Project {
    /// The file at `path`, whether the rule is asked about it or not.
    #[must_use]
    pub const fn file<'a>(&'a self, path: &'a str) -> File<'a> {
        File { path, known: &self.known }
    }

    /// Every file.
    pub fn files(&self) -> impl Iterator<Item = File<'_>> + Clone {
        self.files.iter().map(|path| self.file(path))
    }

    /// Those in a language the spec names, tests left out.
    pub fn code(&self) -> impl Iterator<Item = File<'_>> + Clone {
        self.code.iter().map(|path| self.file(path))
    }

    /// Whether what the file at `one` declares could be in that at `other`: they are of one package, or both of
    /// none, and so of the one project there is; and where there are layers, in the same.
    #[must_use]
    pub fn joins(&self, one: &str, other: &str) -> bool {
        let home = |path: &str| {
            let file = self.file(path);
            let place = file.places().pop().map(|place| place.instance);
            (place, file.package().map(|package| package.manifest))
        };
        home(one) == home(other)
    }

    /// Those of `files` whose path is `glob`, or all; and that nothing is, for each of its alternatives that
    /// none is.
    pub fn matching<'a>(
        &self,
        files: impl Iterator<Item = File<'a>> + Clone,
        glob: Option<&str>,
    ) -> (Vec<File<'a>>, Vec<Finding>) {
        let Some(glob) = glob else { return (files.collect(), Vec::new()) };
        let parts = glob.split('|').map(str::trim);
        let idle = parts.filter(|part| !files.clone().any(|file| word::matches(part, file.path)));
        let idle = idle.map(Finding::nowhere).collect();
        (files.filter(|file| word::matches(glob, file.path)).collect(), idle)
    }

    /// `words`, kinds joined by `|`, when each is one that a language here has.
    ///
    /// # Errors
    ///
    /// With the first that is not: what asks for it is true of whatever is written.
    pub fn kinds(&self, words: String) -> Result<String> {
        for word in words.split('|') {
            let kind = Kind::ALL.iter().find(|kind| kind.word() == word);
            let known = || Kind::ALL.iter().map(|kind| kind.word()).collect::<Vec<_>>().join(", ");
            let kind = kind.ok_or_else(|| format!("`{word}` is no kind: {}", known()))?;
            if !self.code.is_empty() && !code::is_spoken(*kind) {
                return Err(format!("no language here has a `{word}`"));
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
    pub fn run(&self, program: &str, args: &[&str], directory: &str) -> Result<Output> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let process::Output { status, stdout, stderr } = process::run(program, &args, directory)?;
        Ok(Output { directory: directory.to_owned(), status, stdout, stderr })
    }
}

/// Runs `check` on what the linter sent: what [`rule!`](crate::rule) exports.
///
/// # Errors
///
/// When the configuration does not make sense.
#[doc(hidden)]
pub fn run(check: impl Fn(&Config, &Project) -> Result, request: Request) -> Result {
    let config: Config =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = check(&config, &Project::from(request))?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    config.spent()?;
    Ok(found)
}
