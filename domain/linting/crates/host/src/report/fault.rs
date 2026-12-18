//! What the host itself finds wrong, and no rule: in the spec, and in how the repository says
//! what is checked.

use std::collections::BTreeMap;

use graph::{File, Graph, Suppression};
use spec::{Chain, Check, Files, Layer, Path, Patterns, Permission, Rule, Scope, Source, Spec};

use super::{finding::Finding, line::Line};
use crate::{guest::run::Run, layout::locate};

/// Something wrong that the host tells itself.
pub(crate) enum Fault<'a> {
    /// A file does not parse from `line` on, or at all.
    ParseStop { path: &'a str, line: Option<Line> },
    /// Two layers beside each other both have `file`, and `more` files beside it.
    Overlap { first: &'a Layer, later: &'a Layer, file: Path, more: usize },
    /// A path of a layer where no file is.
    EmptyLayerPath { layer: &'a Layer, path: &'a str },
    /// A glob of `ignore`, `tests` or an `except` that covers nothing.
    UnusedGlob { line: spec::Line, glob: &'a str },
    /// A language no file is in: its name, and where the spec names it.
    UnusedLanguage { name: &'a str, language: &'a Source },
    /// A rule no check uses.
    UnusedRule(&'a Rule),
    /// A permission a rule has to run a command, and never uses.
    UnusedPermission { rule: &'a Rule, permission: &'a Permission },
    /// An `except` that names a code file, which can say so itself.
    ExceptNamesCodeFile { except: &'a Scope, file: &'a str },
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
    pub(crate) fn parse_stops(graph: &'a Graph) -> Vec<Self> {
        let stop = |file: &'a File| {
            // At 0, none of it parses.
            let line = file.broken?;
            Some(Self::ParseStop { path: &file.path, line: (line > 0).then(|| Line::from(line)) })
        };
        graph.files.iter().filter_map(stop).collect()
    }

    /// The layers of `spec` that have the same files of `graph`: once for any two, as that is
    /// one mistake, with the first of those files and how many more.
    pub(crate) fn overlaps(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let layers = spec.layers();
        let files: Files = graph.files.iter().map(locate).collect();
        let mut pairs: BTreeMap<(Chain, Chain), (Path, usize)> = BTreeMap::new();
        for overlap in layers.overlaps(&files) {
            let pair = pairs.entry((overlap.first, overlap.second));
            pair.and_modify(|(_, more)| *more += 1).or_insert((overlap.file, 0));
        }
        let fault = |((first, later), (file, more)): ((Chain, Chain), (Path, usize))| {
            Some(Self::Overlap {
                first: layers.get(&first)?,
                later: layers.get(&later)?,
                file,
                more,
            })
        };
        pairs.into_iter().filter_map(fault).collect()
    }

    /// The paths of the layers of `spec` where no file of `graph` is.
    pub(crate) fn empty_layer_paths(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let layers = spec.layers();
        let files: Files = graph.files.iter().map(locate).collect();
        let empty = layers.unmatched(&files).into_iter().filter_map(|unmatched| {
            let layer = layers.get(&unmatched.layer)?;
            Some(Self::EmptyLayerPath { layer, path: unmatched.pattern.as_str() })
        });
        empty.collect()
    }

    /// The `ignore` globs of `spec` that match no file `graph` leaves out, and its `tests`
    /// globs that match no file it has.
    pub(crate) fn unused_globs(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let left_out: Vec<Path> = graph.ignored.iter().map(|path| Path::from(&**path)).collect();
        let files: Vec<Path> = graph.files.iter().map(|file| Path::from(&*file.path)).collect();
        let of_ignore = spec.ignores().iter();
        let of_ignore =
            of_ignore.flat_map(|one| Self::unmatched(one.patterns(), one.line(), &left_out));
        let of_tests = spec.tests().iter();
        let of_tests = of_tests.flat_map(|one| Self::unmatched(one.patterns(), one.line(), &files));
        of_ignore.chain(of_tests).collect()
    }

    /// The globs of `patterns`, a line of the spec at `line`, that match none of `paths`.
    pub(crate) fn unmatched(patterns: &'a Patterns, line: spec::Line, paths: &[Path]) -> Vec<Self> {
        let unmatched = patterns.unmatched(paths).into_iter();
        unmatched.map(|glob| Self::UnusedGlob { line, glob: glob.as_str() }).collect()
    }

    /// The languages of `spec` that no file of `graph` is in, and no manifest: where there are
    /// only manifests, they are what it is there for.
    pub(crate) fn unused_languages(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let is_used = |name: &str| {
            let files = graph.files.iter().filter_map(|file| file.language.as_deref());
            let mut all = files.chain(graph.packages.iter().map(|package| &*package.language));
            all.any(|one| one.definition.name == name)
        };
        // The graph has the spec's languages, in its order.
        let names = graph.languages.iter().map(|language| language.definition.name.as_str());
        let unused = spec.languages().iter().zip(names).filter(|(_, name)| !is_used(name));
        unused.map(|(language, name)| Self::UnusedLanguage { name, language }).collect()
    }

    /// The rules of `spec` that no check uses.
    pub(crate) fn unused_rules(spec: &'a Spec) -> Vec<Self> {
        let is_used = |rule: &&Rule| spec.checks().iter().any(|one| one.rule() == rule.name());
        spec.rules().iter().filter(|rule| !is_used(rule)).map(Self::UnusedRule).collect()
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
            let is_used =
                |permission: &&Permission| runs.iter().any(|run| run.used.contains(permission));
            let unused = rule.permissions().iter().filter(|permission| !is_used(permission));
            faults.extend(unused.map(|permission| Self::UnusedPermission { rule, permission }));
        }
        faults
    }

    /// The `except` globs of `spec` that name a code file of `graph`, which can say so itself.
    pub(crate) fn excepted_code_files(spec: &'a Spec, graph: &'a Graph) -> Vec<Self> {
        let code = graph.files.iter().filter(|file| file.language.is_some());
        let named = code.flat_map(|file| {
            let excepts = spec.checks().iter().flat_map(Check::excepts);
            let named = excepts.filter(|except| except.patterns().names(&Path::from(&*file.path)));
            named.map(|except| Self::ExceptNamesCodeFile { except, file: &file.path })
        });
        named.collect()
    }

    /// The finding that tells it: a file's of the rule `parse` or `allow`, else arch.spec's at
    /// the line that says what is wrong.
    pub(crate) fn finding(self) -> Finding {
        match self {
            Self::ParseStop { path, line } => {
                let message = "does not parse from here: that part is not checked".to_owned();
                Finding::new("parse", path, line, message)
                    .hint("fix it, or `ignore` it in arch.spec")
            }
            Self::Overlap { first, later, file, more } => {
                let more = if more > 0 { format!(" and {more} more") } else { String::new() };
                let (first, name) = (first.name(), later.name());
                let message = format!("`{first}` and `{name}` both have {file}{more}");
                Finding::of_spec(later.line(), message).hint("give each layer paths of its own")
            }
            Self::EmptyLayerPath { layer, path } => {
                let message = format!("nothing of `{}` is at `{path}`", layer.name());
                Finding::of_spec(layer.line(), message).hint("fix its path, or remove it")
            }
            Self::UnusedGlob { line, glob } => {
                Finding::of_spec(line, format!("`{glob}` covers nothing")).hint("remove it")
            }
            Self::UnusedLanguage { name, language } => {
                let message = format!("no file is in `{name}`");
                Finding::of_spec(language.line(), message)
                    .hint("remove it: it can come back with one")
            }
            Self::UnusedRule(rule) => {
                let message = format!("nothing is checked with `{}`", rule.name());
                Finding::of_spec(rule.line(), message).hint("use it, or remove it")
            }
            Self::UnusedPermission { rule, permission } => {
                let message =
                    format!("lets `{}` run `{permission}`, which it does not", rule.name());
                Finding::of_spec(rule.line(), message).hint("remove it")
            }
            Self::ExceptNamesCodeFile { except, file } => {
                let message = format!("excepts {file}, which can say so itself");
                Finding::of_spec(except.line(), message)
                    .hint("a comment there: linter:allow <rule> -- <why>")
            }
            Self::CommentWithoutRule(file, allow) => comment(file, allow, "names no rule"),
            Self::CommentUnknownRule(file, allow, rule) => {
                comment(file, allow, format!("names `{rule}`, which is no rule of arch.spec"))
            }
            Self::CommentWithoutReason(file, allow) => comment(file, allow, "does not say why"),
            Self::CommentLetsOffNothing(file, allow, rule) => {
                comment(file, allow, format!("lets `{rule}` off, which finds nothing here"))
            }
        }
    }
}

/// That `message` is wrong with `allow`, a comment of `file`.
fn comment(file: &File, allow: &Suppression, message: impl Into<String>) -> Finding {
    let line = Some(Line::from(allow.line));
    Finding::new("allow", &file.path, line, message.into())
        .hint("linter:allow <rule> -- <why>, or remove it")
}
