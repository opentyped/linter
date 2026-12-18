//! What the manifests of a family of languages say, by their paths.

use std::{collections::BTreeMap, sync::Arc};

use anyhow::{Context as _, Result};
use lang::Language;
use relative_path::RelativePath;

use crate::pack::contract;
use crate::{Pack, Parent, Place, Tree, Version, Workspace};

/// What each manifest of a family of languages says, by its path, in the order of the files. Paths
/// are from the root.
#[derive(Clone, Debug)]
pub(crate) struct ManifestMap {
    /// The first language of the family.
    language: Arc<Language>,
    map: BTreeMap<String, contract::manifests::Manifest>,
}

impl ManifestMap {
    /// What those `pack` reads in `tree` say. One that inherits from others by their place is
    /// read again with their texts: where they are is only known from what each says alone.
    pub(crate) fn read(tree: Tree, pack: &Pack) -> Result<Self> {
        let named = pack.manifest_name().into_iter().flat_map(|name| tree.find_by_name(name));
        let texts = named.map(|path| Ok((path.as_str(), tree.text(path)?)));
        let texts: BTreeMap<&str, String> = texts.collect::<Result<_>>()?;
        let read = |path: &str,
                    text: &str,
                    above: &[String]|
         -> Result<(String, contract::manifests::Manifest)> {
            let mut manifest = pack.manifest(text, above).with_context(|| path.to_owned())?;
            manifest.root(RelativePath::new(path).parent().map_or("", RelativePath::as_str));
            Ok((path.to_owned(), manifest))
        };
        let alone = texts.iter().map(|(path, text)| read(path, text, &[]));
        let language = Arc::clone(&pack.language);
        let alone = Self { language, map: alone.collect::<Result<_>>()? };
        let again = texts.iter().filter_map(|(path, text)| {
            let above = alone.above(path).into_iter().filter_map(|one| texts.get(one).cloned());
            let above: Vec<String> = above.collect();
            (!above.is_empty()).then(|| read(path, text, &above))
        });
        let again: Vec<_> = again.collect::<Result<_>>()?;
        let Self { language, mut map } = alone;
        map.extend(again);
        Ok(Self { language, map })
    }

    pub(crate) fn get(&self, path: &str) -> Option<&contract::manifests::Manifest> {
        self.map.get(path)
    }

    /// The paths of those the one at `path` inherits from by their place, the nearest first, as
    /// far as they are here and none comes again.
    pub(crate) fn above(&self, path: &str) -> Vec<&str> {
        let (mut above, mut at) = (Vec::new(), path);
        while let Some(Parent::At(place)) = self.get(at).and_then(|one| one.inherits.as_ref()) {
            match self.parent(at, place) {
                Some(next) if next != path && !above.contains(&next) => above.push(next),
                _ => break,
            }
            at = above[above.len() - 1];
        }
        above
    }

    /// The path of the one the manifest at `path` names as its parent at `place`: the manifest
    /// there, or of the same file name in the directory there, whose name and version agree.
    fn parent(&self, path: &str, place: &Place) -> Option<&str> {
        let directory = |path: &str| {
            RelativePath::new(path).parent().map(RelativePath::to_owned).unwrap_or_default()
        };
        let full = directory(path).join_normalized(&place.path);
        let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
        let at = |one: &str| one == full || directory(one) == full && name(one) == name(path);
        let called =
            |one: &contract::manifests::Manifest| place.name.is_none() || one.name == place.name;
        let of = |one: &contract::manifests::Manifest| match (&place.version, &one.version) {
            (Some(asked), Version::Said(version)) => asked == version,
            _ => true,
        };
        let found = self.map.iter().find(|(one, said)| at(one) && called(said) && of(said));
        found.map(|(one, _)| one.as_str())
    }

    /// The workspaces those that are one say.
    pub(crate) fn workspaces(&self) -> Result<Vec<Workspace>> {
        let roots = self.map.iter().filter_map(|(path, manifest)| {
            Some(Workspace::new(&self.language, path, manifest.workspace.clone()?))
        });
        roots.collect()
    }

    /// Whether `workspace` is of their family.
    pub(crate) fn is_of_family(&self, workspace: &Workspace) -> bool {
        workspace.language.definition.family() == self.language.definition.family()
    }

    /// Those in `directory`.
    pub(crate) fn in_directory<'a>(
        &'a self,
        directory: &'a str,
    ) -> impl Iterator<Item = (&'a String, &'a contract::manifests::Manifest)> {
        self.map.iter().filter(move |(path, _)| {
            RelativePath::new(path).parent().map_or("", RelativePath::as_str) == directory
        })
    }

    /// Those that `name` is what other manifests call.
    pub(crate) fn find_by_name<'a>(
        &'a self,
        name: &'a str,
    ) -> impl Iterator<Item = (&'a String, &'a contract::manifests::Manifest)> {
        self.map.iter().filter(move |(_, one)| one.name.as_deref() == Some(name))
    }

    /// Each, with what `change` makes of it.
    pub(crate) fn map(
        &self,
        change: impl Fn(&str, contract::manifests::Manifest) -> contract::manifests::Manifest,
    ) -> Self {
        let map = self.map.iter().map(|(path, one)| (path.clone(), change(path, one.clone())));
        Self { language: Arc::clone(&self.language), map: map.collect() }
    }
}

impl<'a> IntoIterator for &'a ManifestMap {
    type Item = (&'a String, &'a contract::manifests::Manifest);
    type IntoIter = std::collections::btree_map::Iter<'a, String, contract::manifests::Manifest>;

    fn into_iter(self) -> Self::IntoIter {
        self.map.iter()
    }
}
