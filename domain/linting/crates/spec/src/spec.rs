use config::Config;

use crate::{layer::Layer, layers::Layers, line::Line, patterns::Patterns};

/// What `arch.spec` says.
#[derive(Default)]
pub struct Spec {
    /// Where each language's file is: paths or URLs.
    pub languages: Vec<Spoken>,
    /// Where the files of architects are that the project has of its own.
    pub architects: Vec<Spoken>,
    /// The rules, by the name checks use.
    pub rules: Vec<Rule>,
    /// The outermost layers.
    pub(crate) layers: Vec<Layer>,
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
    pub line: Line,
}

/// One use of a rule.
pub struct Check {
    /// The node itself; its name is the rule's.
    pub config: Config,
    /// The layers around it, outermost first.
    pub layers: Vec<String>,
    /// Its line in the spec.
    pub line: Line,
    /// It as the spec has it.
    pub text: String,
    /// Where it is not held against the code.
    pub except: Vec<Paths>,
}

/// A file the spec names: of a language or an architect.
#[derive(Clone, Debug)]
pub struct Spoken {
    /// Its file: a URL, or a path from the root.
    pub path: String,
    /// Its line in the spec.
    pub line: Line,
}

/// Paths the spec says something of.
pub struct Paths {
    /// Its paths, from the root.
    pub patterns: Patterns,
    /// Its line in the spec.
    pub line: Line,
}

impl Spec {
    /// Its file's name.
    // linter:allow once -- a rule is compiled apart, and knows nothing of this
    pub const FILE: &str = "arch/arch.spec";

    /// The outermost layers.
    #[must_use]
    pub fn layers(&self) -> Layers<'_> {
        Layers::from(&self.layers[..])
    }

    /// Every module it names: paths and URLs.
    pub fn modules(&self) -> impl Iterator<Item = &str> {
        let rules = self.rules.iter().map(|rule| rule.module.as_str());
        self.languages.iter().map(|one| one.path.as_str()).chain(rules)
    }
}
