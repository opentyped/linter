use contract::Config;
use globset::GlobMatcher;

use crate::layer::Layer;

/// What `arch.spec` says.
#[derive(Default)]
pub struct Spec {
    /// Where each language's file is: paths or URLs.
    pub languages: Vec<String>,
    /// The rules, by the name checks use.
    pub rules: Vec<Rule>,
    /// The outermost layers; the first that matches a file has it.
    pub layers: Vec<Layer>,
    /// Every check, in order.
    pub checks: Vec<Check>,
    /// What is not looked at, beside what Git ignores.
    pub ignore: Vec<Paths>,
    /// What is test code as a whole.
    pub tests: Vec<Paths>,
}

/// A rule module the spec names.
pub struct Rule {
    /// What checks call it.
    pub name: String,
    /// Its module: a path or a URL.
    pub module: String,
    /// The programs it may run.
    pub run: Vec<String>,
}

/// One use of a rule.
pub struct Check {
    /// The node itself; its name is the rule's.
    pub config: Config,
    /// The layers around it, outermost first.
    pub layers: Vec<String>,
    /// Its line in the spec.
    pub line: usize,
    /// Where it is not held against the code.
    pub except: Vec<Paths>,
}

/// Paths the spec says something of.
pub struct Paths {
    /// Globs, from the root.
    pub globs: Vec<GlobMatcher>,
    /// Its line in the spec.
    pub line: usize,
}

impl Paths {
    /// Whether `path` is one of them.
    #[must_use]
    pub fn has(&self, path: &str) -> bool {
        self.globs.iter().any(|glob| glob.is_match(path))
    }

    /// The globs that are none of `paths`: they say something of nothing.
    pub fn idle<'a>(&self, paths: &(impl Iterator<Item = &'a str> + Clone)) -> Vec<&str> {
        let idle = |glob: &&GlobMatcher| !paths.clone().any(|path| glob.is_match(path));
        self.globs.iter().filter(idle).map(|glob| glob.glob().glob()).collect()
    }
}

impl Spec {
    /// Its file's name.
    pub const FILE: &str = "arch.spec";

    /// Every module it names: paths and URLs.
    pub fn modules(&self) -> impl Iterator<Item = &str> {
        let rules = self.rules.iter().map(|rule| rule.module.as_str());
        self.languages.iter().map(String::as_str).chain(rules)
    }
}
