//! Names a project has for its own files, as `@/button` for `src/button`: said in a file of its
//! own for all that is below it.

use std::collections::{HashMap, hash_map::Entry};

use anyhow::{Context as _, Result};
use word::path::{above, along, parent, starts, within};

use crate::{Aliasing, Covers, Other, Spot};
use crate::{
    Ecosystem, Package, Project, glob::Glob, lead::Lead, mapping::Mapping, mappings::Mappings,
    pattern::Pattern,
};

/// What each directory that has such a file says, by its path: for each kind of them, those that
/// come first before others.
#[derive(Default)]
pub struct Settings(Vec<HashMap<String, Setting>>);

/// What one such file says, with what it takes from others. Paths are from the root.
#[derive(Clone, Default)]
struct Setting {
    /// Where it is.
    directory: String,
    /// Where every name is looked for that is no alias.
    base: Option<String>,
    names: Mappings,
    /// The files it speaks for: all below it, when it does not say.
    files: Option<Vec<String>>,
    include: Option<Vec<Glob>>,
    exclude: Option<Vec<Glob>>,
    /// Those that speak for parts of what is below it.
    refers: Vec<Self>,
}

impl Settings {
    /// What those in `project` say that `of` knows: in each directory, the first kind before
    /// others.
    pub(crate) fn read(of: &Ecosystem, project: Project, packages: &[Package]) -> Result<Self> {
        let setting = |path: &str| -> Result<(Setting, Aliasing)> {
            let (from, says) = says(of, project, packages, path, &mut Vec::new())?;
            Ok((Setting::new(path, &from, &says)?, says))
        };
        let whole = |path: &String| -> Result<Setting> {
            let (own, says) = setting(path)?;
            let refers = says.refers.iter().filter_map(|one| meant(project, packages, path, one));
            let refers = refers.map(|one| Ok(setting(&one)?.0)).collect::<Result<_>>()?;
            Ok(Setting { refers, ..own })
        };
        let kinds =
            of.language.definition.package.as_ref().into_iter().flat_map(|one| &one.aliases);
        let read = |called: &Vec<String>| {
            let mut all = HashMap::new();
            let paths = called.iter().flat_map(|name| project.find_named(Pattern::from(&**name)));
            for path in paths {
                let Entry::Vacant(first) = all.entry(parent(path).to_owned()) else { continue };
                first.insert(whole(path)?);
            }
            Ok(all)
        };
        kinds.map(read).collect::<Result<_>>().map(Self)
    }

    /// What `text`, named in the file at `path`, is: of what `find` has at the paths it may be at.
    /// Where several files say it, and not the same, it is not known.
    pub fn find<T: PartialEq>(
        &self,
        path: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.0.iter().find_map(|kind| {
            let nearest = above(path).find_map(|directory| kind.get(directory))?;
            let of = nearest.of(path).into_iter();
            let mut found = of.filter_map(|one| one.paths(text).iter().find_map(|path| find(path)));
            let first = found.next()?;
            found.all(|other| other == first).then_some(first)
        })
    }
}

/// What the settings file at `path` says, with what it takes from others, and the directory its
/// names are from. A path is from the root, or from who asks.
fn says(
    of: &Ecosystem,
    project: Project,
    packages: &[Package],
    path: &str,
    seen: &mut Vec<String>,
) -> Result<(String, Aliasing)> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let directory = parent(path).to_owned();
    if seen.iter().any(|one| one == path) {
        return Ok((directory, nothing()));
    }
    seen.push(path.to_owned());
    let own = of.packager.aliases(name, &project.text(path)?);
    let own = own.with_context(|| path.to_owned())?;
    let mut own = own.unwrap_or_else(nothing);
    let covers = &mut own.covers;
    let covers = [&mut covers.files, &mut covers.include, &mut covers.exclude];
    let spots = covers.into_iter().flatten().flatten().chain(&mut own.base);
    for spot in spots.filter(|spot| !spot.asker) {
        spot.path = along(&directory, &spot.path);
    }
    // The last it takes something from comes before others.
    let (mut from, mut names) = (directory, own.names.take());
    for other in own.extends.iter().rev().filter_map(|one| meant(project, packages, path, one)) {
        let (where_from, other) = says(of, project, packages, &other, seen)?;
        if names.is_none() && other.names.is_some() {
            (from, names) = (where_from, other.names);
        }
        own.base = own.base.or(other.base);
        own.covers.files = own.covers.files.or(other.covers.files);
        own.covers.include = own.covers.include.or(other.covers.include);
        own.covers.exclude = own.covers.exclude.or(other.covers.exclude);
    }
    seen.pop();
    Ok((from, Aliasing { names, ..own }))
}

/// What a file says that says nothing.
const fn nothing() -> Aliasing {
    let covers = Covers { files: None, include: None, exclude: None };
    Aliasing { extends: Vec::new(), refers: Vec::new(), base: None, names: None, covers }
}

/// The file of `project` that the one at `path` means by `other`. One of a package from outside is
/// not there.
fn meant(project: Project, packages: &[Package], path: &str, other: &Other) -> Option<String> {
    let here = |path: &String| project.has(path);
    match other {
        Other::Beside(paths) => paths.iter().map(|one| along(parent(path), one)).find(here),
        Other::Packaged(names) => names.iter().find_map(|name| {
            let of = packages.iter().filter(|one| starts(name, one.called(), "/"));
            let of = of.max_by_key(|one| one.called().len())?;
            let rest = &name[of.called().len()..];
            Some(along(of.directory(), rest)).filter(here)
        }),
    }
}

impl Setting {
    /// What the file at `path` `says`, its names from the directory `from`.
    fn new(path: &str, from: &str, says: &Aliasing) -> Result<Self> {
        let directory = parent(path).to_owned();
        let full =
            |from: &str, spot: &Spot| along(if spot.asker { &directory } else { from }, &spot.path);
        let base = says.base.as_ref().map(|base| full("", base));
        // With a base, paths are from that.
        let from = base.as_deref().unwrap_or(from);
        let names = says.names.iter().flatten().map(|one| {
            Mapping::new(&one.name, one.paths.iter().map(|spot| full(from, spot)).collect())
        });
        let paths = |all: &Vec<Spot>| all.iter().map(|one| full("", one)).collect::<Vec<_>>();
        let globs = |all| -> Result<Vec<Glob>> {
            let globs = paths(all).into_iter().map(|glob| glob.parse());
            globs.collect::<Result<_, _>>().with_context(|| path.to_owned())
        };
        Ok(Self {
            names: names.collect(),
            files: says.covers.files.as_ref().map(paths),
            include: says.covers.include.as_ref().map(globs).transpose()?,
            exclude: says.covers.exclude.as_ref().map(globs).transpose()?,
            refers: Vec::new(),
            base,
            directory,
        })
    }

    /// Who speaks for the file at `path`. One that none covers may be part of any all the same: what
    /// they cover may import it.
    fn of(&self, path: &str) -> Vec<&Self> {
        if self.refers.is_empty() || self.covers(path) {
            return vec![self];
        }
        let covers: Vec<&Self> = self.refers.iter().filter(|one| one.covers(path)).collect();
        match covers.is_empty() {
            false => covers,
            true if self.names.is_empty() => self.refers.iter().collect(),
            true => vec![self],
        }
    }

    fn covers(&self, path: &str) -> bool {
        if self.files.iter().flatten().any(|file| file == path) {
            return true;
        }
        let included = match &self.include {
            Some(include) => include.iter().any(|glob| glob.matches(path)),
            None => self.files.is_none() && within(&self.directory, path),
        };
        let excluded = self.exclude.iter().flatten().any(|glob| glob.matches(path));
        included && !excluded
    }

    /// Where `text` may be, the first that is there counts: where the alias that says most of it
    /// has it, or else below `base`.
    fn paths(&self, text: &str) -> Vec<String> {
        let below = || self.base.iter().map(|base| along(base, text)).collect();
        self.names.lead(text).map_or_else(below, Lead::paths)
    }
}

#[cfg(test)]
mod tests {
    use super::Setting;
    use crate::mapping::Mapping;

    fn named(base: Option<&str>, names: &[(&str, &[&str])]) -> Setting {
        let own = |text: &&str| (*text).to_owned();
        let names =
            names.iter().map(|(name, paths)| Mapping::new(name, paths.iter().map(own).collect()));
        Setting { base: base.map(str::to_owned), names: names.collect(), ..Setting::default() }
    }

    #[test]
    fn below_the_base_is_only_what_no_alias_is_for() {
        let one = named(Some("app"), &[("@/*", &["src/*"])]);
        assert_eq!(one.paths("@/b/c"), ["src/b/c"]);
        assert_eq!(one.paths("b/c"), ["app/b/c"]);
        assert!(named(None, &[]).paths("react").is_empty());
    }

    #[test]
    fn who_covers_a_file_speaks_for_it() {
        let part = |file: &str| {
            let mut part = named(None, &[(file, &[])]);
            part.directory = file.to_owned();
            part.files = Some(vec![file.to_owned()]);
            part
        };
        let one = Setting { refers: vec![part("a"), part("b")], ..part("own") };
        let of =
            |path: &str| one.of(path).iter().map(|it| it.directory.clone()).collect::<String>();
        assert_eq!((of("own"), of("a"), of("b")), ("own".into(), "a".into(), "b".into()));
        assert_eq!(of("none"), "own");
    }
}
