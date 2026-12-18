//! What the host itself finds wrong, and no rule: in the spec, and in how the repository says
//! what is checked.

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use graph::{File, Graph, Suppression};
use spec::{Check, Command, Except, Files, Language, Layer, Path, Patterns, Rule, Spec};

use crate::{finding::Finding, layout::locate, line::Line, outcome::Run};

/// Something wrong that the host tells itself.
pub(crate) enum Fault<'a> {
    /// A file does not parse from a line on.
    ParseStop(&'a File),
    /// Two layers beside each other both have `file`, and `more` files beside it.
    Overlap { first: &'a Layer, later: &'a Layer, file: Path, more: usize },
    /// A path of a layer where no file is.
    EmptyLayerPath { layer: &'a Layer, path: &'a str },
    /// A glob of `ignore`, `tests` or an `except` that covers nothing.
    UnusedGlob { line: spec::Line, glob: &'a str },
    /// A language no file is in: its name, and where the spec names it.
    UnusedLanguage { name: &'a str, language: &'a Language },
    /// A rule no check uses.
    UnusedRule(&'a Rule),
    /// A command a rule may run, and never asks for.
    UnusedPermission { rule: &'a Rule, permission: &'a Command },
    /// An `except` that names a code file, which can say so itself.
    ExceptNamesCodeFile { except: &'a Except, file: &'a str },
    /// A `linter:allow` comment that names no rule.
    CommentWithoutRule(&'a File, &'a Suppression),
    /// A `linter:allow` comment that names a rule arch.spec has not.
    CommentUnknownRule(&'a File, &'a Suppression, &'a str),
    /// A `linter:allow` comment that does not say why.
    CommentWithoutReason(&'a File, &'a Suppression),
    /// A `linter:allow` comment that lets off a rule which finds nothing in its reach.
    CommentLetsOffNothing(&'a File, &'a Suppression, &'a str),
}

impl<'a> Fault<'a> {
    /// The files of `graph` that do not parse.
    pub(crate) fn parse_stops(graph: &'a Graph) -> impl Iterator<Item = Self> {
        graph.files.iter().filter(|file| file.broken.is_some()).map(Self::ParseStop)
    }

    /// The layers of `spec` that have the same files of `graph`: once for any two, as that is
    /// one mistake, with the first of those files.
    pub(crate) fn overlaps(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let layers = spec.layers();
        let files: Files = graph.files.iter().map(locate).collect();
        let mut both = BTreeMap::new();
        for overlap in layers.overlaps(&files) {
            let pair = (overlap.first.clone(), overlap.second.clone());
            both.entry(pair).or_insert((overlap, 0)).1 += 1;
        }
        let fault = |(overlap, files): (spec::Overlap, usize)| {
            let (first, later) = (layers.get(&overlap.first)?, layers.get(&overlap.second)?);
            Some(Self::Overlap { first, later, file: overlap.file, more: files - 1 })
        };
        both.into_values().filter_map(fault).collect()
    }

    /// What `spec` says of nothing in `graph`: globs, layer paths, languages and rules.
    pub(crate) fn unused(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let files: Vec<Path> = graph.files.iter().map(|file| Path::from(&*file.path)).collect();
        let ignored: Vec<Path> = graph.ignored.iter().map(|path| Path::from(&**path)).collect();
        let lines = spec.ignores().iter();
        let lines = lines.flat_map(|one| Self::unused_globs(one.patterns(), one.line(), &ignored));
        let mut faults: Vec<Self> = lines.collect();
        let tests = spec.tests().iter();
        faults.extend(tests.flat_map(|one| Self::unused_globs(one.patterns(), one.line(), &files)));
        let layers = spec.layers();
        let all: Files = graph.files.iter().map(locate).collect();
        let empty = layers.unmatched(&all).into_iter().filter_map(|unmatched| {
            let layer = layers.get(&unmatched.layer)?;
            Some(Self::EmptyLayerPath { layer, path: unmatched.pattern.as_str() })
        });
        faults.extend(empty);
        faults.extend(Self::unused_languages(spec, graph));
        let is_used = |rule: &&Rule| spec.checks().iter().any(|one| one.rule() == rule.name());
        faults.extend(spec.rules().iter().filter(|rule| !is_used(rule)).map(Self::UnusedRule));
        faults
    }

    /// The commands a rule may run, and none of its checks that `ran` asked for. A rule none
    /// of whose checks ran is not judged so.
    pub(crate) fn unused_permissions(spec: &'a Spec, ran: &[(&Check, Run)]) -> Vec<Self> {
        let mut faults = Vec::new();
        for rule in spec.rules().iter() {
            let of_rule = ran.iter().filter(|(check, _)| check.rule() == rule.name());
            let runs: Vec<&Run> = of_rule.map(|(_, run)| run).collect();
            if runs.is_empty() {
                continue;
            }
            let is_used = |command: &&Command| runs.iter().any(|run| run.used.contains(command));
            let unused = rule.commands().iter().filter(|command| !is_used(command));
            faults.extend(unused.map(|permission| Self::UnusedPermission { rule, permission }));
        }
        faults
    }

    /// The globs of `patterns`, a line of the spec at `line`, that are none of `all`.
    pub(crate) fn unused_globs(
        patterns: &'a Patterns,
        line: spec::Line,
        all: &[Path],
    ) -> Vec<Self> {
        let unused = patterns.unmatched(all).into_iter();
        unused.map(|glob| Self::UnusedGlob { line, glob: glob.as_str() }).collect()
    }

    /// The languages of `spec` that no file of `graph` is in, and no manifest: where there are
    /// only manifests, they are what it is there for.
    fn unused_languages(spec: &'a Spec, graph: &'a Graph) -> impl Iterator<Item = Self> {
        let is_used = |name: &str| {
            let files = graph.files.iter().filter_map(|file| file.language.as_deref());
            let mut all = files.chain(graph.packages.iter().map(|package| &*package.language));
            all.any(|one| one.definition.name == name)
        };
        // The graph has the spec's languages, in its order.
        let names = graph.languages.iter().map(|language| language.definition.name.as_str());
        let unused = spec.languages().iter().zip(names).filter(move |(_, name)| !is_used(name));
        unused.map(|(language, name)| Self::UnusedLanguage { name, language })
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
                Finding::of_spec(Line::from(layer.line()), message)
            }
            Self::UnusedGlob { line, .. } => Finding::of_spec(Line::from(line), message),
            Self::ExceptNamesCodeFile { except, .. } => {
                Finding::of_spec(Line::from(except.line()), message)
            }
            Self::UnusedLanguage { language, .. } => {
                Finding::of_spec(Line::from(language.line()), message)
            }
            Self::UnusedRule(rule) | Self::UnusedPermission { rule, .. } => {
                Finding::of_spec(Line::from(rule.line()), message)
            }
        };
        finding.hint(hint)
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
                write!(f, "`{}` and `{}` both have {file}", first.name(), later.name())?;
                if *more > 0 {
                    write!(f, " and {more} more")?;
                }
                Ok(())
            }
            Self::EmptyLayerPath { layer, path } => {
                write!(f, "nothing of `{}` is at `{path}`", layer.name())
            }
            Self::UnusedGlob { glob, .. } => write!(f, "`{glob}` covers nothing"),
            Self::UnusedLanguage { name, .. } => write!(f, "no file is in `{name}`"),
            Self::UnusedRule(rule) => write!(f, "nothing is checked with `{}`", rule.name()),
            Self::UnusedPermission { rule, permission } => {
                write!(f, "lets `{}` run `{permission}`, which it does not", rule.name())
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
