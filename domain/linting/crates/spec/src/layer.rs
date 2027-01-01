//! A layer, and what is of layers: what one says of itself and how general it is, the chain that names it, the
//! files layers place, the instances they place them in and where each file is, and the overlaps and vacancies found
//! among those files.

mod chain;
mod claim;
mod description;
mod file;
mod files;
mod instance;
mod level;
mod overlap;
mod places;
mod vacancy;

pub use chain::Chain;
pub(crate) use claim::Claim;
pub use description::Description;
pub use file::File;
pub use files::Files;
pub use instance::Instance;
pub use level::{Level, UnknownLevel};
pub use overlap::Overlap;
pub use places::Places;
pub use vacancy::Vacancy;

use crate::{globs::Globs, keyword::Keyword, line::Line, mistake::Mistake, name::Name, node::Node};

/// A part of the repository, named, and the layers inside it.
#[derive(Clone, Debug)]
pub struct Layer {
    name: Name,
    description: Option<Description>,
    level: Option<Level>,
    globs: Globs,
    inner: Vec<Self>,
    line: Line,
}

impl Layer {
    /// What `node`, a `layer` line, says of itself: its own line, and its `describe`. `around` is the level of the
    /// nearest layer around it that says one. Nothing is inside it yet.
    ///
    /// # Errors
    ///
    /// When it has no name and paths, a path that is no glob, a property, or does not describe itself well.
    pub(crate) fn read(node: Node, around: Option<Level>) -> Result<Self, Mistake> {
        // The lines inside are read apart: its `describe` here, and the rest by the spec.
        let (name, globs) = node.read_own(|setting| {
            let texts = setting.texts().map_err(|it| node.refuse(it))?;
            let Some((name, paths)) = texts.split_first().filter(|(_, paths)| !paths.is_empty())
            else {
                return Err(node.refuse("layer \"<name>\" \"<path>\"…"));
            };
            let globs = Globs::read(paths.iter().map(String::as_str));
            Ok((name.clone(), globs.map_err(|it| node.refuse(it))?))
        })?;
        let mut descriptions =
            node.inside().filter(|inner| inner.keyword() == Some(Keyword::Describe));
        let first = descriptions.next();
        if let Some(second) = descriptions.next() {
            return Err(second.refuse(format!("`{name}` is described twice")));
        }
        let description = first.map(Description::read).transpose()?;
        let level = description.as_ref().and_then(Description::level).or(around);
        let name = Name::from(name.as_str());
        Ok(Self { name, description, level, globs, inner: Vec::new(), line: node.line() })
    }

    /// Keep a layer and its children together under a unique sibling name.
    pub(crate) fn add_to(
        mut self,
        siblings: &mut Vec<Self>,
        inner: Vec<Self>,
    ) -> Result<(), Mistake> {
        if siblings.iter().any(|known| known.name == self.name) {
            return Err(Mistake::new(self.line, format!("layer `{}` is defined twice", self.name)));
        }
        self.inner = inner;
        siblings.push(self);
        Ok(())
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
    pub fn globs(&self) -> &Globs {
        &self.globs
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

    /// The instance in which it holds `file`: the first of the file's that one of its globs matches.
    pub(crate) fn claim(&self, file: &File) -> Option<Claim> {
        file.claim(|path| self.globs.holds(path))
    }
}
