use config::Level;

use crate::{
    description::Description, file::File, instance::Instance, line::Line, name::Name,
    patterns::Patterns,
};

/// A part of the repository, named, and the layers inside it.
#[derive(Debug)]
pub struct Layer {
    name: Name,
    description: Option<Description>,
    level: Option<Level>,
    patterns: Patterns,
    inner: Vec<Self>,
    line: Line,
}

impl Layer {
    /// The one called `name` at `patterns`, described so or not, on `line`; `around` is the level of the nearest
    /// layer around it that says one. Nothing is inside it yet.
    pub(crate) fn new(
        name: Name,
        description: Option<Description>,
        around: Option<Level>,
        patterns: Patterns,
        line: Line,
    ) -> Self {
        let level = description.as_ref().and_then(Description::level).or(around);
        Self { name, description, level, patterns, inner: Vec::new(), line }
    }

    /// The same, holding `inner`.
    pub(crate) fn holding(self, inner: Vec<Self>) -> Self {
        Self { inner, ..self }
    }

    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// What it says of itself, when it does.
    #[must_use]
    pub fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    /// How general it is: as it says, or as the nearest layer around it that says so.
    #[must_use]
    pub fn level(&self) -> Option<Level> {
        self.level
    }

    /// Its paths, from the instance of the layer around it.
    #[must_use]
    pub fn patterns(&self) -> &Patterns {
        &self.patterns
    }

    /// The layers inside it.
    #[must_use]
    pub fn inner(&self) -> &[Self] {
        &self.inner
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }

    /// The instance in which it holds `file`: the first of the file's that one of its patterns matches.
    pub(crate) fn claim(&self, file: &File) -> Option<Instance> {
        file.instances().into_iter().find(|instance| self.patterns.holds(&instance.tried))
    }
}
