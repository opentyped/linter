//! What is at a path of the repository.

mod home;
mod instance;
mod instances;
mod package;

use std::{fs, io::ErrorKind};

use relative_path::RelativePath;

pub use home::Home;
pub use instance::Instance;
pub use instances::Instances;
pub use package::Package;

use crate::{
    Path, Refusal,
    contract::opentyped::linter::{files, packages},
};

/// What is at one path of the repository, a directory being a file as Unix has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Where it is.
    pub path: Path,
    /// Whether the repository has it: one that Git ignores too.
    pub exists: bool,
    /// Whether it is in a language the linter reads: of another there is nothing to ask but its text.
    pub is_code: bool,
    /// The directory it is one with, where its language has it so: `src/a` of `src/a.rs`, which is what
    /// `src/a/` holds.
    pub stem: Option<Path>,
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
            is_code: files::is_known(text),
            stem: files::stem(text).map(Path::from),
            instances: Instances::from(files::instances(text)),
            package: packages::packaged(text).map(Package::from),
        }
    }

    /// The path of the unit it is in: its directory, where a language has the files of a directory be one
    /// namespace, `.` at the root; its own path otherwise.
    #[must_use]
    pub fn unit(&self) -> String {
        files::unit(self.path.text())
    }

    /// What a path of the spec may name of it, as a layer's does, the shortest first: each as what the path has to
    /// match, and the module that is. Each directory its unit is in, then the directory of its stem, then the unit
    /// itself, named by its stem when it has one. Of a unit that is the root, none.
    pub(crate) fn claims(&self) -> Vec<(Path, Path)> {
        let unit = self.unit();
        // The root is `.` to rules.
        if unit == "." {
            return Vec::new();
        }
        let above = RelativePath::new(&unit).ancestors().skip(1).map(RelativePath::as_str);
        let mut above: Vec<&str> = above.filter(|it| !it.is_empty()).collect();
        above.reverse();
        let mut all: Vec<(Path, Path)> =
            above.into_iter().map(|directory| (directory.into(), directory.into())).collect();
        all.extend(self.stem.iter().map(|stem| (stem.clone(), stem.clone())));
        let own = self.stem.clone().unwrap_or_else(|| Path::from(unit.as_str()));
        all.push((Path::from(unit), own));
        all
    }

    /// Where it is at home: the innermost instance it is in, and the manifest of its package.
    #[must_use]
    pub fn home(&self) -> Home {
        let instance = self.instances.innermost().map(|instance| instance.path.clone());
        Home::new(instance, self.package.as_ref().map(|package| package.manifest.clone()))
    }

    /// What is in it, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(&self) -> Result<Option<String>, Refusal> {
        // The linter gives a rule the repository at `/`, to read and no more.
        match fs::read_to_string(std::path::Path::new("/").join(self.path.text())) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{}: {error}", self.path).into()),
        }
    }
}
