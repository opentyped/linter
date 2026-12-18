//! What the host itself finds wrong, and no rule: in the spec, and in how the repository says
//! what is checked.

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use graph::{Allow, File, Graph};
use spec::{Check, Layer, Paths, Rule, Spec, Spoken, empty, overlap};

use crate::{finding::Finding, line::Line, located::located, outcome::Ran, permission::Permission};

/// Something wrong that the host tells itself.
pub(crate) enum Fault<'a> {
    /// A file does not parse from a line on.
    ParseStop(&'a File),
    /// Two layers beside each other both have `file`, and `more` files beside it.
    Overlap { first: &'a Layer, later: &'a Layer, file: &'a str, more: usize },
    /// A path of a layer where no file is.
    EmptyLayerPath { layer: &'a Layer, path: &'a str },
    /// A glob of `ignore`, `tests` or an `except` that covers nothing.
    UnusedGlob { paths: &'a Paths, glob: &'a str },
    /// A language no file is in: its name, and where the spec names it.
    UnusedLanguage { name: &'a str, spoken: &'a Spoken },
    /// A rule no check uses.
    UnusedRule(&'a Rule),
    /// A command a rule may run, and never asks for.
    UnusedPermission { rule: &'a Rule, permission: &'a str },
    /// An `except` that names a code file, which can say so itself.
    ExceptNamesCodeFile { paths: &'a Paths, file: &'a str },
    /// A `linter:allow` comment that names no rule.
    CommentWithoutRule(&'a File, &'a Allow),
    /// A `linter:allow` comment that names a rule arch.spec has not.
    CommentUnknownRule(&'a File, &'a Allow, &'a str),
    /// A `linter:allow` comment that does not say why.
    CommentWithoutReason(&'a File, &'a Allow),
    /// A `linter:allow` comment that lets off a rule which finds nothing in its reach.
    CommentLetsOffNothing(&'a File, &'a Allow, &'a str),
}

impl<'a> Fault<'a> {
    /// The files of `graph` that do not parse.
    pub(crate) fn parse_stops(graph: &'a Graph) -> impl Iterator<Item = Self> {
        graph.files.iter().filter(|file| file.broken.is_some()).map(Self::ParseStop)
    }

    /// The layers of `spec` that have the same files of `graph`: once for any two, as that is
    /// one mistake.
    pub(crate) fn overlaps(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let mut both: BTreeMap<(usize, usize), Self> = BTreeMap::new();
        for file in &graph.files {
            let Some((first, later)) = overlap(&spec.layers, located(file)) else { continue };
            let fault = || Self::Overlap { first, later, file: &file.path, more: 0 };
            both.entry((later.line, first.line)).and_modify(Self::one_more).or_insert_with(fault);
        }
        both.into_values().collect()
    }

    /// What `spec` says of nothing in `graph`: globs, layer paths, languages and rules.
    pub(crate) fn unused(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let files = || graph.files.iter().map(|file| file.path.as_str());
        let ignored = || graph.ignored.iter().map(String::as_str);
        let mut faults: Vec<Self> =
            spec.ignore.iter().flat_map(|paths| Self::unused_globs(paths, ignored)).collect();
        faults.extend(spec.tests.iter().flat_map(|paths| Self::unused_globs(paths, files)));
        let all: Vec<_> = graph.files.iter().map(located).collect();
        let empty = empty(&spec.layers, &all).into_iter();
        faults.extend(empty.map(|(layer, path)| Self::EmptyLayerPath { layer, path }));
        faults.extend(Self::unused_languages(spec, graph));
        let is_used = |rule: &&Rule| spec.checks.iter().any(|one| one.config.name == rule.name);
        faults.extend(spec.rules.iter().filter(|rule| !is_used(rule)).map(Self::UnusedRule));
        faults
    }

    /// The commands a rule may run, and none of its checks that `ran` asked for. A rule none
    /// of whose checks ran is not judged so.
    pub(crate) fn unused_permissions(spec: &'a Spec, ran: &[(&Check, Ran)]) -> Vec<Self> {
        let mut faults = Vec::new();
        for rule in &spec.rules {
            let of_rule = ran.iter().filter(|(check, _)| check.config.name == rule.name);
            let runs: Vec<&Ran> = of_rule.map(|(_, ran)| ran).collect();
            if runs.is_empty() {
                continue;
            }
            let is_used = |words: &&String| {
                let permission = Permission::from(words.as_str());
                runs.iter().any(|ran| ran.used.contains(&permission))
            };
            let unused = rule.run.iter().filter(|words| !is_used(words));
            faults.extend(unused.map(|permission| Self::UnusedPermission { rule, permission }));
        }
        faults
    }

    /// The `except` globs of `spec` that name a code file of `graph`.
    pub(crate) fn except_code_files(
        spec: &'a Spec,
        graph: &'a Graph,
    ) -> impl Iterator<Item = Self> {
        let code = graph.files.iter().filter(|file| file.language.is_some());
        code.flat_map(move |file| {
            let excepts = spec.checks.iter().flat_map(|check| &check.except);
            let named = excepts.filter(|paths| paths.names(&file.path));
            named.map(|paths| Self::ExceptNamesCodeFile { paths, file: &file.path })
        })
    }

    /// The globs of `paths` that are none of the paths `all` gives.
    pub(crate) fn unused_globs<I>(paths: &'a Paths, all: impl Fn() -> I) -> Vec<Self>
    where
        I: Iterator<Item = &'a str> + Clone,
    {
        paths.idle(&all()).into_iter().map(|glob| Self::UnusedGlob { paths, glob }).collect()
    }

    /// The languages of `spec` that no file of `graph` is in, and no manifest: where there are
    /// only manifests, they are what it is there for.
    fn unused_languages(spec: &'a Spec, graph: &'a Graph) -> impl Iterator<Item = Self> {
        let is_used = |name: &str| {
            let files = graph.files.iter().filter_map(|file| file.language.as_deref());
            let mut all = files.chain(graph.packages.iter().map(|package| &*package.language));
            all.any(|one| one.name() == name)
        };
        let names = graph.languages.iter().map(|language| language.name());
        let unused = spec.languages.iter().zip(names).filter(move |(_, name)| !is_used(name));
        unused.map(|(spoken, name)| Self::UnusedLanguage { name, spoken })
    }

    /// The finding that tells it: a file's of the rule `parse` or `allow`, else arch.spec's at
    /// the line that says what is wrong.
    pub(crate) fn finding(self) -> Finding {
        let (message, hint) = (self.to_string(), self.hint());
        let finding = match self {
            Self::ParseStop(file) => {
                // At 0, none of it parses.
                let line = file.broken.filter(|line| *line > 0).map(Line::from);
                Finding::new("parse", &file.path, line, message)
            }
            Self::CommentWithoutRule(file, allow)
            | Self::CommentUnknownRule(file, allow, _)
            | Self::CommentWithoutReason(file, allow)
            | Self::CommentLetsOffNothing(file, allow, _) => {
                Finding::new("allow", &file.path, Some(Line::from(allow.line)), message)
            }
            Self::Overlap { later: layer, .. } | Self::EmptyLayerPath { layer, .. } => {
                Finding::of_spec(Line::from(layer.line), message)
            }
            Self::UnusedGlob { paths, .. } | Self::ExceptNamesCodeFile { paths, .. } => {
                Finding::of_spec(Line::from(paths.line), message)
            }
            Self::UnusedLanguage { spoken, .. } => {
                Finding::of_spec(Line::from(spoken.line), message)
            }
            Self::UnusedRule(rule) | Self::UnusedPermission { rule, .. } => {
                Finding::of_spec(Line::from(rule.line), message)
            }
        };
        finding.hint(hint)
    }

    /// The same, with one more file.
    fn one_more(&mut self) {
        if let Self::Overlap { more, .. } = self {
            *more += 1;
        }
    }

    /// How to fix it.
    fn hint(&self) -> &'static str {
        match self {
            Self::ParseStop(_) => "fix it, or `ignore` it in arch.spec",
            Self::Overlap { .. } => "give each layer paths of its own",
            Self::EmptyLayerPath { .. } => "fix its path, or remove it",
            Self::UnusedGlob { .. } | Self::UnusedPermission { .. } => "remove it",
            Self::UnusedLanguage { .. } => "remove it: it can come back with one",
            Self::UnusedRule(_) => "use it, or remove it",
            Self::ExceptNamesCodeFile { .. } => "a comment there: linter:allow <rule> -- <why>",
            Self::CommentWithoutRule(..)
            | Self::CommentUnknownRule(..)
            | Self::CommentWithoutReason(..)
            | Self::CommentLetsOffNothing(..) => "linter:allow <rule> -- <why>, or remove it",
        }
    }
}

/// What is wrong.
impl Display for Fault<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::ParseStop(_) => write!(f, "does not parse from here: that part is not checked"),
            Self::Overlap { first, later, file, more } => {
                write!(f, "`{}` and `{}` both have {file}", first.name, later.name)?;
                if *more > 0 {
                    write!(f, " and {more} more")?;
                }
                Ok(())
            }
            Self::EmptyLayerPath { layer, path } => {
                write!(f, "nothing of `{}` is at `{path}`", layer.name)
            }
            Self::UnusedGlob { glob, .. } => write!(f, "`{glob}` covers nothing"),
            Self::UnusedLanguage { name, .. } => write!(f, "no file is in `{name}`"),
            Self::UnusedRule(rule) => write!(f, "nothing is checked with `{}`", rule.name),
            Self::UnusedPermission { rule, permission } => {
                write!(f, "lets `{}` run `{permission}`, which it does not", rule.name)
            }
            Self::ExceptNamesCodeFile { file, .. } => {
                write!(f, "excepts {file}, which can say so itself")
            }
            Self::CommentWithoutRule(..) => write!(f, "names no rule"),
            Self::CommentUnknownRule(.., rule) => {
                write!(f, "names `{rule}`, which is no rule of arch.spec")
            }
            Self::CommentWithoutReason(..) => write!(f, "does not say why"),
            Self::CommentLetsOffNothing(.., rule) => {
                write!(f, "lets `{rule}` off, which finds nothing here")
            }
        }
    }
}
