use std::collections::BTreeMap;

use graph::{Allow, File, Graph};
use serde::Serialize;
use spec::{Check, Located, Paths, Rule, Spec, empty, overlap};
use ts_rs::TS;

use crate::located::located;

/// One thing that is wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
pub struct Finding {
    /// Where: a file or directory, from the root.
    pub path: String,
    /// The line, when it is about one.
    pub line: Option<u32>,
    /// The rule that says so.
    pub rule: String,
    /// What is wrong.
    pub message: String,
    /// How to fix it.
    pub hint: Option<String>,
    /// The line of `arch.spec` that asks for it.
    pub spec: usize,
}

/// What a check of the whole project found.
#[derive(Debug, Default, Serialize, TS)]
pub struct Findings {
    /// What has to be fixed, by path.
    pub findings: Vec<Finding>,
    /// What is wrong, and was accepted: see `arch.accepted`.
    pub known: Vec<Finding>,
    /// What the spec lets stand.
    pub excepted: Vec<Finding>,
    /// The rules that were not asked, as they run programs: whatever they find is not here.
    pub unasked: Vec<String>,
}

impl Findings {
    /// Adds what `check` found, but for what it excepts.
    pub(crate) fn add(&mut self, check: &Check, found: Vec<crate::bindings::Finding>) {
        let found = found.into_iter().map(|found| {
            let about = found.path == Spec::FILE;
            Finding {
                path: if found.path.is_empty() { ".".to_owned() } else { found.path },
                line: if about { Some(check.line as u32) } else { found.line },
                rule: check.config.name.clone(),
                message: found.message,
                hint: found.hint,
                spec: check.line,
            }
        });
        let covers = |found: &Finding| check.except.iter().any(|paths| paths.has(&found.path));
        let (covered, left): (Vec<_>, Vec<_>) = found.partition(covers);
        for paths in &check.except {
            self.idle(paths, &covered.iter().map(|found| found.path.as_str()));
        }
        self.findings.extend(left);
        self.excepted.extend(covered);
    }

    /// Adds what `spec` says of nothing in `graph`.
    pub(crate) fn unused(&mut self, spec: &Spec, graph: &Graph) {
        let files: Vec<&str> = graph.files.iter().map(|file| file.path.as_str()).collect();
        for paths in &spec.ignore {
            self.idle(paths, &graph.ignored.iter().map(String::as_str));
        }
        for paths in &spec.tests {
            self.idle(paths, &files.iter().copied());
        }
        let all: Vec<Located> = graph.files.iter().map(located).collect();
        for (layer, path) in empty(&spec.layers, &all) {
            let message = format!("nothing of `{}` is at `{path}`", layer.name);
            self.about_spec(layer.line, &message, "fix its path, or remove it");
        }
        for (spoken, language) in spec.languages.iter().zip(&graph.languages) {
            let files = graph.files.iter().filter_map(|file| file.language.as_ref());
            // Where there are only manifests, they are what it is there for.
            let mut known = files.chain(graph.packages.iter().map(|package| &package.language));
            if !known.any(|known| known.name() == language.name()) {
                let message = format!("no file is in `{}`", language.name());
                self.about_spec(spoken.line, &message, "remove it: it can come back with one");
            }
        }
        let unused = |rule: &&Rule| !spec.checks.iter().any(|one| one.config.name == rule.name);
        for rule in spec.rules.iter().filter(unused) {
            let message = format!("nothing is checked with `{}`", rule.name);
            self.about_spec(rule.line, &message, "use it, or remove it");
        }
    }

    /// Adds each glob of `paths` that is none of `all`.
    pub(crate) fn idle<'a>(
        &mut self,
        paths: &Paths,
        all: &(impl Iterator<Item = &'a str> + Clone),
    ) {
        for glob in paths.idle(all) {
            self.about_spec(paths.line, &format!("`{glob}` covers nothing"), "remove it");
        }
    }

    /// Sets aside what comments in `file` let off. One without a reason, or of a rule the spec
    /// does not have, lets nothing off; that, or finding nothing to let off, is a finding.
    pub(crate) fn allow(&mut self, file: &File, rules: &[Rule]) {
        for allow in &file.allows {
            let unknown = allow.rules.iter().find(|name| !rules.iter().any(|it| it.name == **name));
            let wrong = match unknown {
                _ if allow.rules.is_empty() => Some("names no rule".to_owned()),
                Some(name) => Some(format!("names `{name}`, which is no rule of arch.spec")),
                None if allow.reason.is_empty() => Some("does not say why".to_owned()),
                None => self.let_off(file, allow),
            };
            self.findings.extend(wrong.map(|message| Finding {
                path: file.path.clone(),
                line: Some(allow.line),
                rule: "allow".to_owned(),
                message,
                hint: Some("linter:allow <rule> -- <why>, or remove it".to_owned()),
                spec: 0,
            }));
        }
    }

    /// Sets aside what `allow` is about; what is wrong with it when one of its rules finds
    /// nothing there.
    fn let_off(&mut self, file: &File, allow: &Allow) -> Option<String> {
        let about = |found: &Finding| {
            let rule = allow.rules.contains(&found.rule) && found.path == file.path;
            rule && allow.covers(found.line)
        };
        let all = std::mem::take(&mut self.findings);
        let (covered, left): (Vec<_>, Vec<_>) = all.into_iter().partition(about);
        self.findings = left;
        let silent = |name: &&String| {
            !covered.iter().any(|it| it.rule == **name) && !self.unasked.contains(name)
        };
        let idle = allow.rules.iter().find(silent);
        self.excepted.extend(covered);
        idle.map(|name| format!("lets `{name}` off, which finds nothing here"))
    }

    /// Adds that part of `path`, from `line`, does not parse: no rule saw that part.
    pub(crate) fn unread(&mut self, path: &str, line: u32) {
        self.findings.push(Finding {
            path: path.to_owned(),
            line: Some(line).filter(|line| *line > 0),
            rule: "parse".to_owned(),
            message: "does not parse from here: that part is not checked".to_owned(),
            hint: Some("fix it, or `ignore` it in arch.spec".to_owned()),
            spec: 0,
        });
    }

    /// Adds which layers of `spec` have the same files of `graph`: once for any two, as that is one mistake.
    pub(crate) fn unsure(&mut self, spec: &Spec, graph: &Graph) {
        let mut both: BTreeMap<(usize, usize), (String, usize)> = BTreeMap::new();
        for file in &graph.files {
            let Some((one, other)) = overlap(&spec.layers, located(file)) else { continue };
            let says =
                || (format!("`{}` and `{}` both have {}", one.name, other.name, file.path), 0);
            both.entry((other.line, one.line)).or_insert_with(says).1 += 1;
        }
        for ((line, _), (says, files)) in both {
            let more = if files > 1 { format!(" and {} more", files - 1) } else { String::new() };
            self.about_spec(line, &format!("{says}{more}"), "give each layer paths of its own");
        }
    }

    /// Adds a finding about the spec itself.
    pub(crate) fn about_spec(&mut self, line: usize, message: &str, hint: &str) {
        self.findings.push(Finding {
            path: Spec::FILE.to_owned(),
            line: Some(line as u32),
            rule: "spec".to_owned(),
            message: message.to_owned(),
            hint: Some(hint.to_owned()),
            spec: line,
        });
    }

    /// Leaves what is about one of `paths`, files or directories: in it, or said of a directory
    /// it is in or of the spec. All of it when there is none.
    pub fn narrow(&mut self, paths: &[String]) {
        let within = |directory: &str, path: &str| {
            let rest = path.strip_prefix(directory);
            let below = rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
            below || matches!(directory, "" | ".")
        };
        let about = |found: &Finding, path: &String| {
            found.path == Spec::FILE || within(path, &found.path) || within(&found.path, path)
        };
        for found in [&mut self.findings, &mut self.known, &mut self.excepted] {
            found.retain(|one| paths.is_empty() || paths.iter().any(|path| about(one, path)));
        }
    }

    /// Everything that is wrong, known or not.
    pub fn all(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().chain(&self.known)
    }

    /// The same, in order.
    pub(crate) fn sorted(mut self) -> Self {
        self.findings.sort();
        self.findings.dedup();
        self
    }
}
