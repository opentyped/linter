use config::Config;
use globset::GlobMatcher;

use crate::layer::Layer;

/// What `arch.spec` says.
#[derive(Default)]
pub struct Spec {
    /// Where each language's file is: paths or URLs.
    pub languages: Vec<Spoken>,
    /// Where the file of the model is that code is searched with, beside its words.
    pub model: Option<Spoken>,
    /// Where the files of architects are that the project has of its own.
    pub architects: Vec<Spoken>,
    /// The rules, by the name checks use.
    pub rules: Vec<Rule>,
    /// The outermost layers.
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
    /// The commands it may run: a program, and what its arguments start with.
    pub run: Vec<String>,
    /// Its line in the spec.
    pub line: usize,
}

/// One use of a rule.
pub struct Check {
    /// The node itself; its name is the rule's.
    pub config: Config,
    /// The layers around it, outermost first.
    pub layers: Vec<String>,
    /// Its line in the spec.
    pub line: usize,
    /// It as the spec has it.
    pub text: String,
    /// Where it is not held against the code.
    pub except: Vec<Paths>,
}

/// A file the spec names: of a language, a model or an architect.
#[derive(Clone, Debug)]
pub struct Spoken {
    /// Its file: a URL, or a path from the root.
    pub path: String,
    /// Its line in the spec.
    pub line: usize,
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

    /// Whether `path` is written there itself, and not only like one of them.
    #[must_use]
    pub fn names(&self, path: &str) -> bool {
        self.globs.iter().any(|glob| glob.glob().glob() == path)
    }

    /// The globs that are none of `paths`: they say something of nothing.
    pub fn idle<'a>(&self, paths: &(impl Iterator<Item = &'a str> + Clone)) -> Vec<&str> {
        let idle = |glob: &&GlobMatcher| !paths.clone().any(|path| glob.is_match(path));
        self.globs.iter().filter(idle).map(|glob| glob.glob().glob()).collect()
    }
}

impl Spec {
    /// Its file's name.
    // linter:allow once -- a rule is compiled apart, and knows nothing of this
    pub const FILE: &str = "arch/arch.spec";

    /// Every module it names: paths and URLs.
    pub fn modules(&self) -> impl Iterator<Item = &str> {
        let rules = self.rules.iter().map(|rule| rule.module.as_str());
        self.languages.iter().chain(&self.model).map(|one| one.path.as_str()).chain(rules)
    }
}
