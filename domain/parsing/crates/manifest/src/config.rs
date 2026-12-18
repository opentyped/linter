//! What holds for the files below one alias file, a file that gives names to paths.

use std::iter;

use anyhow::{Context as _, Result};
use word::path::{along, parent, starts};

use crate::pack::mapper::opentyped::packages::mappings::{self as said, File};
use crate::{
    Pack, Package, Project, coverage::Coverage, glob::Glob, lead::Lead, location::Location,
    mapping::Mapping, mappings::Mappings,
};

/// What holds for the files below an alias file, with what it extends. Paths are from the root.
#[derive(Clone, Debug, Default)]
pub(crate) struct Config {
    /// Where the file is.
    directory: String,
    /// Where a name is looked for that no alias is for.
    base: Option<String>,
    names: Mappings,
    coverage: Coverage,
    /// Those it refers to, each with none of its own: they speak for parts of what is below it.
    references: Vec<Self>,
}

/// One of the files an alias file takes from, itself the first: where it is, and what it says.
struct Layer {
    path: String,
    said: said::Mapping,
}

impl Config {
    /// What the alias file at `path` says, with what it extends and what it refers to. What it
    /// names in a package is looked for among `packages`.
    pub(crate) fn read(
        pack: &Pack,
        project: Project,
        packages: &[Package],
        path: &str,
    ) -> Result<Self> {
        let alone = |path: &str| -> Result<(Self, Layer)> {
            let own = Layer::read(pack, project, path)?;
            let extended = own.extended(pack, project, packages, &mut vec![path.to_owned()])?;
            Ok((Self::of(path, &own, &extended)?, own))
        };
        let (config, own) = alone(path)?;
        let references =
            own.said.references.iter().filter_map(|one| meant(project, packages, path, one));
        let references = references.map(|one| Ok(alone(&one)?.0)).collect::<Result<_>>()?;
        Ok(Self { references, ..config })
    }

    /// What holds for the file at `path`, which says `own` and takes from `extended`: each
    /// thing from the first that says it.
    fn of(path: &str, own: &Layer, extended: &[Layer]) -> Result<Self> {
        let directory = parent(path);
        let layers = || iter::once(own).chain(extended);
        let first = |said: fn(&said::Mapping) -> Option<&Vec<said::Location>>| {
            layers().find_map(|layer| Some(layer.locate(said(&layer.said)?)))
        };
        let at = |all: Vec<Location>| all.iter().map(|one| one.at(directory)).collect::<Vec<_>>();
        let globs = |all| {
            let globs = at(all).into_iter().map(|glob| glob.parse::<Glob>());
            globs.collect::<Result<_, _>>().with_context(|| path.to_owned())
        };
        let base = layers().find_map(|layer| layer.said.base.as_ref().map(|one| (layer, one)));
        let base = base.map(|(layer, one)| Location::new(layer.directory(), one).at(directory));
        let coverage = Coverage {
            files: first(|said| said.coverage.files.as_ref()).map(at),
            include: first(|said| said.coverage.include.as_ref()).map(globs).transpose()?,
            exclude: first(|said| said.coverage.exclude.as_ref()).map(globs).transpose()?,
        };
        let names = Self::names(directory, base.as_deref(), layers());
        Ok(Self { directory: directory.to_owned(), base, names, coverage, references: Vec::new() })
    }

    /// The names of the first of `layers` that has them, asked from `directory`: what they lead
    /// to is from `base`, when there is one.
    fn names<'a>(
        directory: &str,
        base: Option<&str>,
        mut layers: impl Iterator<Item = &'a Layer>,
    ) -> Mappings {
        let first = layers.find_map(|layer| Some((layer, layer.said.aliases.as_ref()?)));
        let Some((layer, names)) = first else { return Mappings::default() };
        let path = |one: &Location| {
            base.map_or_else(|| one.at(directory), |base| one.from(base, directory))
        };
        let mapping = |alias: &said::Alias| {
            Mapping::new(&alias.name, layer.locate(&alias.targets).iter().map(path).collect())
        };
        names.iter().map(mapping).collect()
    }

    /// Who speaks for the file at `path`. One that none covers may be part of any all the same: what
    /// they cover may import it.
    pub(crate) fn speakers(&self, path: &str) -> Vec<&Self> {
        if self.references.is_empty() || self.covers(path) {
            return vec![self];
        }
        let covers: Vec<&Self> = self.references.iter().filter(|one| one.covers(path)).collect();
        match covers.is_empty() {
            false => covers,
            true if self.names.is_empty() => self.references.iter().collect(),
            true => vec![self],
        }
    }

    fn covers(&self, path: &str) -> bool {
        self.coverage.covers(&self.directory, path)
    }

    /// Where `text` may be, the first that is there counts: where the name that fixes most of it
    /// leads, or else below `base`.
    pub(crate) fn paths(&self, text: &str) -> Vec<String> {
        let below = || self.base.iter().map(|base| along(base, text)).collect();
        self.names.lead(text).map_or_else(below, Lead::paths)
    }
}

impl Layer {
    /// What the alias file at `path` says.
    fn read(pack: &Pack, project: Project, path: &str) -> Result<Self> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let said = pack.mapping(name, &project.text(path)?).with_context(|| path.to_owned())?;
        Ok(Self { path: path.to_owned(), said })
    }

    /// What it extends, the last extended first, each followed by what it extends in turn: one
    /// of `seen`, which it is extended along, is not again.
    fn extended(
        &self,
        pack: &Pack,
        project: Project,
        packages: &[Package],
        seen: &mut Vec<String>,
    ) -> Result<Vec<Self>> {
        let mut layers = Vec::new();
        let extends = self.said.extends.iter().rev();
        for other in extends.filter_map(|one| meant(project, packages, &self.path, one)) {
            if seen.contains(&other) {
                continue;
            }
            let layer = Self::read(pack, project, &other)?;
            seen.push(other);
            let more = layer.extended(pack, project, packages, seen)?;
            seen.pop();
            layers.push(layer);
            layers.extend(more);
        }
        Ok(layers)
    }

    fn directory(&self) -> &str {
        parent(&self.path)
    }

    /// Where `locations`, written in this file, are.
    fn locate(&self, locations: &[said::Location]) -> Vec<Location> {
        locations.iter().map(|one| Location::new(self.directory(), one)).collect()
    }
}

/// The file of `project` that the alias file at `path` means by `file`. One of a package from
/// outside is not there.
fn meant(project: Project, packages: &[Package], path: &str, file: &File) -> Option<String> {
    let here = |path: &String| project.has(path);
    match file {
        File::Beside(paths) => paths.iter().map(|one| along(parent(path), one)).find(here),
        File::Package(names) => names.iter().find_map(|name| {
            let of = packages.iter().filter(|one| starts(name, one.called(), "/"));
            let of = of.max_by_key(|one| one.called().len())?;
            let rest = &name[of.called().len()..];
            Some(along(of.directory(), rest)).filter(here)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::{coverage::Coverage, mapping::Mapping};

    fn named(base: Option<&str>, names: &[(&str, &[&str])]) -> Config {
        let own = |text: &&str| (*text).to_owned();
        let names =
            names.iter().map(|(name, paths)| Mapping::new(name, paths.iter().map(own).collect()));
        Config { base: base.map(str::to_owned), names: names.collect(), ..Config::default() }
    }

    #[test]
    fn below_the_base_is_only_what_no_name_is_for() {
        let one = named(Some("app"), &[("@/*", &["src/*"])]);
        assert_eq!(one.paths("@/b/c"), ["src/b/c"]);
        assert_eq!(one.paths("b/c"), ["app/b/c"]);
        assert!(named(None, &[]).paths("react").is_empty());
    }

    #[test]
    fn who_covers_a_file_speaks_for_it() {
        let part = |file: &str| {
            let coverage = Coverage { files: Some(vec![file.to_owned()]), ..Coverage::default() };
            Config { directory: file.to_owned(), coverage, ..named(None, &[(file, &[])]) }
        };
        let one = Config { references: vec![part("a"), part("b")], ..part("own") };
        let speakers = |path: &str| {
            one.speakers(path).iter().map(|it| it.directory.clone()).collect::<String>()
        };
        assert_eq!(
            (speakers("own"), speakers("a"), speakers("b")),
            ("own".into(), "a".into(), "b".into())
        );
        assert_eq!(speakers("none"), "own");
    }
}
