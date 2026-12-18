//! An alias file, a file that gives names to paths: what holds for the files below it.

use std::iter;

use anyhow::{Context as _, Result};
use relative_path::RelativePath;
use text::starts;

use super::{Coverage, Path};
use crate::pack::contract;
use crate::{
    Pack, Packages, Tree,
    aliases::{Alias, Aliases},
    glob::Glob,
};

/// An alias file, with what it extends: what holds for the files below it. Paths are from the
/// root.
#[derive(Clone, Debug, Default)]
pub(crate) struct File {
    /// Where the file is.
    directory: String,
    /// Where a name is looked for that no alias is for.
    base: Option<String>,
    aliases: Aliases,
    coverage: Coverage,
    /// Those it refers to, each with none of its own: they speak for parts of what is below it.
    references: Vec<Self>,
}

/// One of the files an alias file is made of, itself the first: where it is, and what it says.
struct Part {
    path: String,
    settings: contract::aliases::Settings,
}

impl File {
    /// What the alias file at `path` says, with what it extends and what it refers to. What it
    /// names in a package is looked for among `packages`.
    pub(crate) fn read(pack: &Pack, tree: Tree, packages: &Packages, path: &str) -> Result<Self> {
        let alone = |path: &str| -> Result<(Self, Part)> {
            let own = Part::read(pack, tree, path)?;
            let extended = own.extended(pack, tree, packages, &mut vec![path.to_owned()])?;
            Ok((Self::of(path, &own, &extended)?, own))
        };
        let (file, own) = alone(path)?;
        let references =
            own.settings.references.iter().filter_map(|one| meant(tree, packages, path, one));
        let references = references.map(|one| Ok(alone(&one)?.0)).collect::<Result<_>>()?;
        Ok(Self { references, ..file })
    }

    /// What holds for the file at `path`, which says `own` and takes from `extended`: each
    /// thing from the first that says it.
    fn of(path: &str, own: &Part, extended: &[Part]) -> Result<Self> {
        let directory = RelativePath::new(path).parent().map_or("", RelativePath::as_str);
        let parts: Vec<&Part> = iter::once(own).chain(extended).collect();
        let at = |(part, all): (&Part, &Vec<contract::aliases::Location>)| -> Vec<String> {
            part.locate(all).iter().map(|one| one.at(directory)).collect()
        };
        let globs = |found| {
            let globs = at(found).into_iter().map(|glob| glob.parse::<Glob>());
            globs.collect::<Result<_, _>>().with_context(|| path.to_owned())
        };
        let base = first(&parts, |one| one.base.as_ref());
        let base = base.map(|(part, one)| Path::new(part.directory(), one).at(directory));
        let coverage = Coverage {
            files: first(&parts, |one| one.coverage.files.as_ref()).map(at),
            include: first(&parts, |one| one.coverage.include.as_ref()).map(globs).transpose()?,
            exclude: first(&parts, |one| one.coverage.exclude.as_ref()).map(globs).transpose()?,
        };
        let written = first(&parts, |one| one.aliases.as_ref());
        let aliases = written.map(|found| Self::aliases(found, directory, base.as_deref()));
        let (directory, references) = (directory.to_owned(), Vec::new());
        Ok(Self { directory, base, aliases: aliases.unwrap_or_default(), coverage, references })
    }

    /// The aliases `part` writes, asked from `directory`: what they lead to is from `base`, when
    /// there is one.
    fn aliases(
        (part, written): (&Part, &Vec<contract::aliases::Alias>),
        directory: &str,
        base: Option<&str>,
    ) -> Aliases {
        let path = |one: &Path| {
            base.map_or_else(|| one.at(directory), |base| one.rebased(base, directory))
        };
        let alias = |one: &contract::aliases::Alias| {
            Alias::new(&one.name, part.locate(&one.targets).iter().map(path).collect())
        };
        written.iter().map(alias).collect()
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
            true if self.aliases.is_empty() => self.references.iter().collect(),
            true => vec![self],
        }
    }

    fn covers(&self, path: &str) -> bool {
        self.coverage.covers(&self.directory, path)
    }

    /// Where `text` may be, the first that is there counts: where the name that fixes most of it
    /// leads, or else below `base`.
    pub(crate) fn paths(&self, text: &str) -> Vec<String> {
        let below = || {
            let below = |base| RelativePath::new(base).join_normalized(text).into_string();
            self.base.iter().map(below).collect()
        };
        self.aliases.paths(text).unwrap_or_else(below)
    }
}

impl Part {
    /// What the alias file at `path` says.
    fn read(pack: &Pack, tree: Tree, path: &str) -> Result<Self> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let settings = pack.alias_file(name, &tree.text(path)?).with_context(|| path.to_owned())?;
        Ok(Self { path: path.to_owned(), settings })
    }

    /// What it extends, the last extended first, each followed by what it extends in turn: one
    /// of `seen`, which it is extended along, is not again.
    fn extended(
        &self,
        pack: &Pack,
        tree: Tree,
        packages: &Packages,
        seen: &mut Vec<String>,
    ) -> Result<Vec<Self>> {
        let mut parts = Vec::new();
        let extends = self.settings.extends.iter().rev();
        for other in extends.filter_map(|one| meant(tree, packages, &self.path, one)) {
            if seen.contains(&other) {
                continue;
            }
            let part = Self::read(pack, tree, &other)?;
            seen.push(other);
            let more = part.extended(pack, tree, packages, seen)?;
            seen.pop();
            parts.push(part);
            parts.extend(more);
        }
        Ok(parts)
    }

    fn directory(&self) -> &str {
        RelativePath::new(&self.path).parent().map_or("", RelativePath::as_str)
    }

    /// Where `locations`, written in this file, are.
    fn locate(&self, locations: &[contract::aliases::Location]) -> Vec<Path> {
        locations.iter().map(|one| Path::new(self.directory(), one)).collect()
    }
}

/// The first of `parts` whose settings say what `find` looks for, with that.
fn first<'a, T>(
    parts: &[&'a Part],
    find: impl Fn(&'a contract::aliases::Settings) -> Option<&'a T>,
) -> Option<(&'a Part, &'a T)> {
    parts.iter().find_map(|part| Some((*part, find(&part.settings)?)))
}

/// The file of `tree` that the alias file at `path` means by `file`. One of a package from
/// outside is not there.
fn meant(
    tree: Tree,
    packages: &Packages,
    path: &str,
    file: &contract::aliases::File,
) -> Option<String> {
    let here = |path: &String| tree.has(path);
    match file {
        contract::aliases::File::Beside(paths) => {
            let directory = RelativePath::new(
                RelativePath::new(path).parent().map_or("", RelativePath::as_str),
            );
            paths.iter().map(|one| directory.join_normalized(one).into_string()).find(here)
        }
        contract::aliases::File::Package(names) => names.iter().find_map(|name| {
            let of = packages.iter().filter(|one| starts(name, one.called(), "/"));
            let of = of.max_by_key(|one| one.called().len())?;
            let rest = &name[of.called().len()..];
            Some(RelativePath::new(of.directory()).join_normalized(rest).into_string()).filter(here)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::File;
    use crate::{alias::Coverage, aliases::Alias};

    fn named(base: Option<&str>, names: &[(&str, &[&str])]) -> File {
        let own = |text: &&str| (*text).to_owned();
        let names =
            names.iter().map(|(name, paths)| Alias::new(name, paths.iter().map(own).collect()));
        File { base: base.map(str::to_owned), aliases: names.collect(), ..File::default() }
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
            File { directory: file.to_owned(), coverage, ..named(None, &[(file, &[])]) }
        };
        let one = File { references: vec![part("a"), part("b")], ..part("own") };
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
