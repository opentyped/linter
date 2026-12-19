//! A file of the code, read.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::{Declaration, Language, Parser, Unit, unit::declaration::Kind};
use packaging::Package;
use position::{Line, Lines};

use crate::Root;

/// A file of the code, read.
#[derive(Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; none when no language reads it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// What it says.
    pub unit: Unit,
}

impl File {
    /// The one at `path`, test code where `test`, in no language: nothing is in it, but for a
    /// manifest of `packages`, which is one node, so that its dependencies are named from it.
    pub(crate) fn unread(path: String, test: bool, packages: &[Package]) -> Self {
        let package = packages.iter().find(|package| package.path == path);
        let name = package.map(|package| package.manifest.name.as_deref().unwrap_or_default());
        // On no line, before the first: nothing of it is read.
        let nowhere = Lines::one(Line::from(0));
        let node = name.map(|name| Declaration::bare(Kind::File, name, nowhere));
        let unit = Unit { declarations: node.into_iter().collect(), ..Unit::default() };
        Self { path, test, unit, ..Self::default() }
    }

    /// The one at `path` under `root`, test code where `test`, read in `language` with `parser`.
    /// A symbolic link is broken at its start: what it leads to is read where it is, or is not
    /// the repository's.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or parsing it was given up.
    pub(crate) fn read(
        path: String,
        test: bool,
        language: &Arc<Language>,
        root: &Root,
        parser: &mut Parser,
    ) -> Result<Self> {
        if root.directory.join(&path).is_symlink() {
            let unit = Unit { error: Some(Line::from(0)), ..Unit::default() };
            return Ok(Self { path, test, unit, ..Self::default() });
        }
        let code = String::from_utf8_lossy(&root.read(&path)?).into_owned();
        let name = path.rsplit('/').next().unwrap_or_default();
        let unit = parser.read(language, name, &code).with_context(|| path.clone())?;
        Ok(Self { path, language: Some(Arc::clone(language)), test, unit })
    }
}
