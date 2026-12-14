use graph::{Allow, File};
use serde::Serialize;
use spec::{Check, Paths, Rule, Spec};

/// One thing that is wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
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
#[derive(Debug, Default, Serialize)]
pub struct Findings {
    /// What has to be fixed, by path.
    pub findings: Vec<Finding>,
    /// What was wrong already when it was last looked at: see `arch.view`.
    pub known: Vec<Finding>,
    /// What the spec lets stand.
    pub excepted: Vec<Finding>,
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
        let idle = allow.rules.iter().find(|name| !covered.iter().any(|it| it.rule == **name));
        self.excepted.extend(covered);
        idle.map(|name| format!("lets `{name}` off, which finds nothing here"))
    }

    /// Adds that part of `path` does not parse: no rule saw that part.
    pub(crate) fn unread(&mut self, path: &str) {
        self.findings.push(Finding {
            path: path.to_owned(),
            line: None,
            rule: "parse".to_owned(),
            message: "part of it does not parse, and is not checked".to_owned(),
            hint: Some("fix it, or `ignore` it in arch.spec".to_owned()),
            spec: 0,
        });
    }

    /// Adds that `path` is in two layers.
    pub(crate) fn unsure(&mut self, path: &str, (one, other): (&str, &str)) {
        self.findings.push(Finding {
            path: path.to_owned(),
            line: None,
            rule: "spec".to_owned(),
            message: format!("is in two layers, `{one}` and `{other}`"),
            hint: Some("give each layer paths of its own in arch.spec".to_owned()),
            spec: 0,
        });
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
