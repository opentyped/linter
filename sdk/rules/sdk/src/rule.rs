use std::collections::BTreeSet;

use config::Config;

use crate::{
    bindings::{
        Finding, Request,
        opentyped::linter::{
            code::{Declared, Kind, Node},
            process::Output,
        },
    },
    project::Project,
};

/// Findings, or what is wrong with the configuration.
pub type Result<T = Vec<Finding>> = std::result::Result<T, String>;

/// Something wrong in `path`.
#[must_use]
pub fn finding(path: &str, line: impl Into<Option<u32>>, message: impl Into<String>) -> Finding {
    Finding { path: path.to_owned(), line: line.into(), message: message.into(), hint: None }
}

impl Finding {
    /// The same, and how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        self.hinted(Some(hint.into()))
    }

    /// The same, and how to fix it when the spec says.
    #[must_use]
    pub fn hinted(self, hint: Option<String>) -> Self {
        Self { hint, ..self }
    }
}

/// What the spec allows, and which of it something needs.
#[derive(Debug)]
pub struct Allowed {
    /// What it is, as written.
    pub names: Vec<String>,
    needed: BTreeSet<String>,
}

impl From<Vec<String>> for Allowed {
    fn from(names: Vec<String>) -> Self {
        Self { names, needed: BTreeSet::new() }
    }
}

impl Allowed {
    /// Whether one of it `is` what is there; those that are, are needed.
    pub fn has(&mut self, is: impl Fn(&str) -> bool) -> bool {
        let mut found = false;
        for name in self.names.iter().filter(|name| is(name)) {
            found = true;
            self.needed.insert(name.clone());
        }
        found
    }

    /// What nothing needed.
    pub fn idle(&self) -> impl Iterator<Item = Finding> {
        self.names.iter().filter(|name| !self.needed.contains(*name)).map(|name| idle(name))
    }

    /// All of it, to be read.
    #[must_use]
    pub fn listed(&self) -> String {
        self.names.join(", ")
    }
}

/// That the spec allows `what` here, and nothing needs it: an allowance is as small as it can
/// be, or it lets in what nobody decided on.
fn idle(what: &str) -> Finding {
    let message = format!("allows `{what}`, which nothing here needs");
    let hint = "remove it: it can come back with what needs it";
    finding("arch.spec", None, message).hint(hint)
}

/// Something the spec does not say.
#[must_use]
pub fn unsaid(message: impl Into<String>) -> Finding {
    finding("arch.spec", None, message)
}

/// That the spec looks at the paths `glob`, and nothing is there: it would pass whatever the
/// code is.
#[must_use]
pub fn nowhere(glob: &str) -> Finding {
    let message = format!("no code is in `{glob}`");
    finding("arch.spec", None, message).hint("fix the path, or remove it")
}

/// Those of `files` that are `glob`, or all of them; and that nothing is, for each of its
/// alternatives that none is.
#[must_use]
pub fn inside<'a>(files: &'a [String], glob: Option<&str>) -> (Vec<&'a String>, Vec<Finding>) {
    let Some(glob) = glob else { return (files.iter().collect(), Vec::new()) };
    let parts = glob.split('|').map(str::trim);
    let idle = parts.filter(|part| !files.iter().any(|path| word::matches(part, path)));
    (files.iter().filter(|path| word::matches(glob, path)).collect(), idle.map(nowhere).collect())
}

/// What `tell` says of each function that is free, and is `of` a type that is written beside it:
/// one of the kinds that are the argument of `config`, in the files that are its `path=`.
///
/// # Errors
///
/// When there are no such kinds.
pub fn homeless(
    config: &Config,
    project: &Project,
    of: impl Fn(&Node) -> Option<&Declared>,
    tell: impl Fn(&Node, &Declared) -> Finding,
) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let path: Option<String> = config.prop("path")?;
    let (paths, mut found) = inside(&project.sources, path.as_deref());
    for path in paths {
        let nodes = crate::code::nodes(path);
        let functions = nodes.iter().filter(|node| node.kind == Kind::Function);
        let of = functions.filter_map(|node| Some((node, of(node)?)));
        let own = of.filter(|(_, of)| {
            word::matches(&kinds, of.kind.word()) && project.together(path, &of.path)
        });
        found.extend(own.map(|(node, of)| tell(node, of)));
    }
    Ok(found)
}

/// That `path` is where only what is `allowed` may be.
#[must_use]
pub fn stray(path: &str, allowed: &[String]) -> Finding {
    let hint = format!("what may be here: {}", allowed.join(", "));
    finding(path, None, "does not belong here").hint(hint)
}

/// The path of `name` in `directory`, which is empty for the root.
#[must_use]
pub fn below(directory: &str, name: &str) -> String {
    if directory.is_empty() { name.to_owned() } else { format!("{directory}/{name}") }
}

/// That a formatter would write `path` otherwise; `command` has it do so.
#[must_use]
pub fn unformatted(path: &str, command: String) -> Finding {
    finding(path, None, "is not formatted").hint(command)
}

/// That `command` did not work in `directory`: what it was to find is not known, so it must
/// not pass.
#[must_use]
pub fn failed(directory: &str, command: &str, output: &Output) -> Finding {
    const ENOUGH: usize = 20;
    let said = if output.stderr.trim().is_empty() { &output.stdout } else { &output.stderr };
    let said = said.trim().lines().take(ENOUGH).collect::<Vec<_>>().join("\n");
    let message = format!("`{command}` ended with status {}:\n{said}", output.status);
    finding(directory, None, message)
}

/// Runs `check` on what the linter sent: what [`rule!`] exports.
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
