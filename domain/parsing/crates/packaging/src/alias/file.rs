//! An alias file, a file that gives names to paths: what holds for the files below it.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use anyhow::{Context as _, Result};
use path::Glob;
use relative_path::RelativePath;

use super::{Alias, Aliases, Coverage, Path};
use crate::{Listing, Pack, contract};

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
pub(super) struct Part {
    path: String,
    settings: contract::aliases::Settings,
}

impl File {
    /// What the alias file at `path` says, with what it extends and what it refers to. Where what
    /// it names in a package is, `locate` says.
    pub(super) fn read(
        listing: Listing,
        pack: &Pack,
        locate: &impl Fn(&str) -> Option<String>,
        cache: &mut HashMap<String, Rc<Part>>,
        path: &str,
    ) -> Result<Self> {
        let mut alone = |path: &str| -> Result<(Self, Rc<Part>)> {
            let own = Part::read(listing, pack, cache, path)?;
            let mut parts = vec![Rc::clone(&own)];
            let mut seen = HashSet::from([path.to_owned()]);
            let mut pending = own.parents(listing, locate).collect::<Vec<_>>();
            // Visit the last parent first. A repeated path cannot supply a new setting.
            while let Some(other) = pending.pop() {
                if !seen.insert(other.clone()) {
                    continue;
                }
                let part = Part::read(listing, pack, cache, &other)?;
                pending.extend(part.parents(listing, locate));
                parts.push(part);
            }
            Ok((Self::of(path, &parts)?, own))
        };
        let (file, own) = alone(path)?;
        let references =
            own.settings.references.iter().filter_map(|one| meant(listing, locate, path, one));
        let references = references.map(|one| Ok(alone(&one)?.0)).collect::<Result<_>>()?;
        Ok(Self { references, ..file })
    }

    /// Take each setting from the first part that specifies it.
    fn of(path: &str, parts: &[Rc<Part>]) -> Result<Self> {
        let directory = path::directory(path);
        let at = |(part, all): (&Part, &Vec<contract::aliases::Location>)| -> Vec<String> {
            part.paths(all).iter().map(|one| one.at(directory)).collect()
        };
        let globs = |found| {
            let globs = at(found).into_iter().map(|glob| glob.parse::<Glob>());
            globs.collect::<Result<_, _>>().with_context(|| path.to_owned())
        };
        let base = first(parts, |one| one.base.as_ref());
        let base = base.map(|(part, one)| Path::new(part.directory(), one).at(directory));
        let coverage = Coverage {
            files: first(parts, |one| one.coverage.files.as_ref()).map(at),
            include: first(parts, |one| one.coverage.include.as_ref()).map(globs).transpose()?,
            exclude: first(parts, |one| one.coverage.exclude.as_ref()).map(globs).transpose()?,
        };
        let written = first(parts, |one| one.aliases.as_ref());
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
            Alias::new(&one.name, part.paths(&one.targets).iter().map(path).collect())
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

    /// Try sources before an output ending supplied by a capture. A written ending
    /// takes precedence, even when both targets expand to the same path.
    pub(crate) fn paths(
        &self,
        text: &str,
        sources: Option<&HashMap<String, Vec<String>>>,
    ) -> Vec<String> {
        let Some(targets) = self.aliases.substitutions(text) else {
            let below = |base| RelativePath::new(base).join_normalized(text).into_string();
            return self.base.iter().map(below).collect();
        };
        let mut paths = Vec::new();
        for (written, path) in targets {
            if let Some(sources) = sources
                && let Some(at) = path.rfind('.')
                && !written.ends_with(&path[at..])
                && let Some(endings) = sources.get(&path[at..])
            {
                paths.extend(endings.iter().map(|ending| format!("{}{ending}", &path[..at])));
            }
            paths.push(path);
        }
        paths
    }
}

impl Part {
    /// Reuse what each file says, before resolving paths for a particular reader.
    fn read(
        listing: Listing,
        pack: &Pack,
        cache: &mut HashMap<String, Rc<Self>>,
        path: &str,
    ) -> Result<Rc<Self>> {
        if let Some(part) = cache.get(path) {
            return Ok(Rc::clone(part));
        }
        let name = RelativePath::new(path).file_name().unwrap_or(path);
        let settings =
            pack.alias_file(name, &listing.text(path)?).with_context(|| path.to_owned())?;
        let part = Rc::new(Self { path: path.to_owned(), settings });
        cache.insert(path.to_owned(), Rc::clone(&part));
        Ok(part)
    }

    fn parents(
        &self,
        listing: Listing,
        locate: &impl Fn(&str) -> Option<String>,
    ) -> impl Iterator<Item = String> {
        self.settings.extends.iter().filter_map(move |one| meant(listing, locate, &self.path, one))
    }

    fn directory(&self) -> &str {
        path::directory(&self.path)
    }

    /// Where `locations`, written in this file, are.
    fn paths(&self, locations: &[contract::aliases::Location]) -> Vec<Path> {
        locations.iter().map(|one| Path::new(self.directory(), one)).collect()
    }
}

/// The first of `parts` whose settings say what `find` looks for, with that.
fn first<'a, T>(
    parts: &'a [Rc<Part>],
    find: impl Fn(&'a contract::aliases::Settings) -> Option<&'a T>,
) -> Option<(&'a Part, &'a T)> {
    parts.iter().find_map(|part| Some((part.as_ref(), find(&part.settings)?)))
}

/// The file of `listing` that the alias file at `path` means by `file`. Where one of a package is,
/// `locate` says: one of a package from outside is nowhere.
fn meant(
    listing: Listing,
    locate: &impl Fn(&str) -> Option<String>,
    path: &str,
    file: &contract::aliases::File,
) -> Option<String> {
    let here = |path: &String| listing.has(path);
    match file {
        contract::aliases::File::Beside(paths) => {
            let directory = RelativePath::new(path::directory(path));
            paths.iter().map(|one| directory.join_normalized(one).into_string()).find(here)
        }
        contract::aliases::File::Package(names) => {
            names.iter().filter_map(|name| locate(name)).find(here)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::File;
    use crate::alias::{Alias, Coverage};

    fn named(base: Option<&str>, names: &[(&str, &[&str])]) -> File {
        let own = |text: &&str| (*text).to_owned();
        let names =
            names.iter().map(|(name, paths)| Alias::new(name, paths.iter().map(own).collect()));
        File { base: base.map(str::to_owned), aliases: names.collect(), ..File::default() }
    }

    #[test]
    fn below_the_base_is_only_what_no_name_is_for() {
        let one = named(Some("app"), &[("@/*", &["src/*"])]);
        assert_eq!(one.paths("@/b/c", None), ["src/b/c"]);
        assert_eq!(one.paths("b/c", None), ["app/b/c"]);
        assert!(named(None, &[]).paths("react", None).is_empty());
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
