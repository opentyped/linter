mod instance;
mod instances;
mod package;
mod unit;

use std::{fs, io::ErrorKind};

pub use instance::Instance;
pub use instances::Instances;
pub use package::Package;
pub use unit::Unit;

use crate::{
    Path, Refusal,
    bindings::opentyped::linter::{files, packages},
};

/// What is at one path of the repository, a directory being a file as Unix has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Where it is.
    pub path: Path,
    /// Whether the repository has it: one that Git ignores too.
    pub exists: bool,
    /// Whether it is in a language the linter reads: of another there is nothing to ask but its text.
    pub code: bool,
    /// The instances of the layers it is in, the outermost first.
    pub instances: Instances,
    /// The package it is in, when a manifest above it says.
    pub package: Option<Package>,
}

impl File {
    /// The one at `path`, as the linter tells it.
    pub(crate) fn told(path: &Path) -> Self {
        let text = path.text();
        Self {
            path: path.clone(),
            exists: files::exists(text),
            code: files::is_known(text),
            instances: files::places(text).into_iter().map(Instance::from).collect(),
            package: packages::packaged(text).map(Package::from),
        }
    }

    /// What it is one module with: its directory, where its language has all files of one be that; itself
    /// otherwise.
    #[must_use]
    pub fn unit(&self) -> Unit {
        Unit::from(files::unit(self.path.text()))
    }

    /// Whether what it declares could be in `other`: they are in the same innermost instance and of the same
    /// package, or in none and of none.
    #[must_use]
    pub fn together(&self, other: &Self) -> bool {
        let instance =
            |file: &Self| file.instances.innermost().map(|instance| instance.path.clone());
        let manifest = |file: &Self| file.package.as_ref().map(|package| package.manifest.clone());
        instance(self) == instance(other) && manifest(self) == manifest(other)
    }

    /// What is in it, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(&self) -> Result<Option<String>, Refusal> {
        match fs::read_to_string(std::path::Path::new("/").join(self.path.text())) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{}: {error}", self.path).into()),
        }
    }
}
