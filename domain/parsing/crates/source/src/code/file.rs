//! A file of the code, read.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::{Declaration, Language, Parser, Unit, unit::declaration::Kind};
use packaging::Package;
use position::{Line, Lines};

use crate::{Revision, Root};

/// A file of the code, read.
#[derive(Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// The language that read it and the digest of its original bytes, absent for unread files.
    pub parsed: Option<(Arc<Language>, Revision)>,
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
    /// A refused path is marked broken before the first line, without parsing its target.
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
        let Some(bytes) = crate::read_source(&root.directory, &path)? else {
            let unit = Unit { error: Some(Line::from(0)), ..Unit::default() };
            return Ok(Self { path, test, unit, ..Self::default() });
        };
        let parsed = Some((Arc::clone(language), Revision::of(&bytes)));
        let code = String::from_utf8_lossy(&bytes);
        let name = path.rsplit('/').next().unwrap_or_default();
        let unit = parser.read(language, name, &code).with_context(|| path.clone())?;
        Ok(Self { path, parsed, test, unit })
    }
}
