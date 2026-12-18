use config::Level;

use crate::{
    description::Description, file::File, instance::Instance, line::Line, name::Name, node::Node,
    patterns::Patterns, refusal::Refusal,
};

/// A part of the repository, named, and the layers inside it.
#[derive(Clone, Debug)]
pub struct Layer {
    name: Name,
    description: Option<Description>,
    level: Option<Level>,
    patterns: Patterns,
    inner: Vec<Self>,
    line: Line,
}

impl Layer {
    /// What `node`, a `layer` line, says of itself: its own line, and its `describe`. `around` is the level of the
    /// nearest layer around it that says one. Nothing is inside it yet.
    ///
    /// # Errors
    ///
    /// When it has no name and paths, a path that is no pattern, a property, or does not describe itself well.
    pub(crate) fn read(node: Node, around: Option<Level>) -> Result<Self, Refusal> {
        // The lines inside are read apart: its `describe` here, and the rest by the draft.
        let (name, patterns) = node.read(&|_| false, |config| {
            let texts = config.texts().map_err(|it| node.refuse(it))?;
            let Some((name, paths)) = texts.split_first().filter(|(_, paths)| !paths.is_empty())
            else {
                return Err(node.refuse("layer \"<name>\" \"<path>\"…"));
            };
            let patterns = Patterns::read(paths.iter().map(String::as_str));
            Ok((name.clone(), patterns.map_err(|it| node.refuse(it))?))
        })?;
        let describes: Vec<Node> =
            node.inside().into_iter().filter(|inner| inner.word() == "describe").collect();
        if let [_, second, ..] = describes[..] {
            return Err(second.refuse(format!("`{name}` is described twice")));
        }
        let description =
            describes.first().map(|describe| Description::read(*describe)).transpose()?;
        let level = description.as_ref().and_then(Description::level).or(around);
        let name = Name::from(name.as_str());
        Ok(Self { name, description, level, patterns, inner: Vec::new(), line: node.line() })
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
