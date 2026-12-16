//! Names a project has for its own files, as `@/button` for `src/button`: said in a file of its
//! own for all that is below it.

use std::{collections::HashMap, fs, iter::successors, path::Path};

use anyhow::{Context as _, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use packager::{Alias, Aliasing, Covers, Other, Packager, Spot};

use crate::{
    Package,
    module::{along, parent, within},
    pattern::{fits, starts},
};

/// What each directory that has such a file says, by its path: for each kind of them, those that
/// come first before others.
#[derive(Default)]
pub(crate) struct Aliases(Vec<HashMap<String, Nearest>>);

/// What the file of a directory says, and those it refers to for parts of what is below it.
struct Nearest {
    own: Given,
    refers: Vec<Given>,
}

/// What one file says, with what it takes from others. Paths are from the root.
#[derive(Clone, Default)]
struct Given {
    /// Where it is.
    directory: String,
    /// Where every name is looked for that is no alias.
    base: Option<String>,
    names: Vec<(String, Vec<String>)>,
    covers: Covered,
}

/// The files one speaks for: all below it, when it does not say.
#[derive(Clone, Default)]
struct Covered {
    files: Option<Vec<String>>,
    include: Option<GlobSet>,
    exclude: Option<GlobSet>,
}

/// Reads the files under `root`, of which the project has `paths`.
pub(crate) struct Reader<'a> {
    pub(crate) packager: &'a Packager,
    pub(crate) root: &'a Path,
    pub(crate) paths: &'a [String],
    pub(crate) packages: &'a [Package],
}

/// What a file says, and what it takes from others, before it is known who asks: a path may be
/// from the directory of who takes it.
#[derive(Clone, Default)]
struct Said {
    base: Option<(String, Spot)>,
    names: Option<(String, Vec<Alias>)>,
    files: Option<(String, Vec<Spot>)>,
    include: Option<(String, Vec<Spot>)>,
    exclude: Option<(String, Vec<Spot>)>,
    refers: Vec<Other>,
}

impl Aliases {
    /// What the files called as one of `kinds` say: in each, the first before others beside it.
    pub(crate) fn read(reader: &Reader, kinds: &[Vec<String>]) -> Result<Self> {
        let kind = |called: &Vec<String>| {
            let mut all = HashMap::new();
            let named = |name: &String, path: &String| path.rsplit('/').next() == Some(name);
            let all_of = |name| reader.paths.iter().filter(move |path| named(name, path));
            for path in called.iter().flat_map(all_of) {
                if !all.contains_key(parent(path)) {
                    all.insert(parent(path).to_owned(), reader.nearest(path)?);
                }
            }
            Ok(all)
        };
        kinds.iter().map(kind).collect::<Result<_>>().map(Self)
    }

    /// What `text`, named in the file at `path`, is: of what `find` has at the paths it may be at.
    /// Where several files say it, and not the same, it is not known.
    pub(crate) fn find<T: PartialEq>(
        &self,
        path: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.0.iter().find_map(|kind| {
            let nearest = above(path).find_map(|directory| kind.get(directory))?;
            let of = nearest.of(path).into_iter();
            let mut found =
                of.filter_map(|given| given.paths(text).iter().find_map(|path| find(path)));
            let first = found.next()?;
            found.all(|other| other == first).then_some(first)
        })
    }
}

/// The directories `path` is in, the nearest first.
fn above(path: &str) -> impl Iterator<Item = &str> {
    successors(Some(parent(path)), |one| (!one.is_empty()).then(|| parent(one)))
}

impl Nearest {
    /// Who speaks for the file at `path`. One that none covers may be part of any all the same: what
    /// they cover may import it.
    fn of(&self, path: &str) -> Vec<&Given> {
        if self.refers.is_empty() || self.own.covers(path) {
            return vec![&self.own];
        }
        let covers: Vec<&Given> = self.refers.iter().filter(|one| one.covers(path)).collect();
        match covers.is_empty() {
            false => covers,
            true if self.own.names.is_empty() => self.refers.iter().collect(),
            true => vec![&self.own],
        }
    }
}

impl Given {
    fn covers(&self, path: &str) -> bool {
        let Covered { files, include, exclude } = &self.covers;
        if files.iter().flatten().any(|file| file == path) {
            return true;
        }
        let included = match include {
            Some(include) => include.is_match(path),
            None => files.is_none() && within(&self.directory, path),
        };
        included && !exclude.as_ref().is_some_and(|exclude| exclude.is_match(path))
    }

    /// Where `text` may be, the first that is there counts: where the alias that says most of it
    /// has it, or else below `base`.
    fn paths(&self, text: &str) -> Vec<String> {
        let mut best: Option<(usize, &str, &Vec<String>)> = None;
        for (name, paths) in &self.names {
            let Some((length, rest)) = fits(name, text) else { continue };
            if best.is_none_or(|(most, ..)| length > most) {
                best = Some((length, rest, paths));
            }
        }
        match best {
            Some((_, rest, paths)) => {
                paths.iter().map(|path| along("", &path.replacen('*', rest, 1))).collect()
            }
            None => self.base.iter().map(|base| along(base, text)).collect(),
        }
    }
}

impl Reader<'_> {
    fn nearest(&self, path: &str) -> Result<Nearest> {
        let said = self.said(path, &mut Vec::new())?;
        let refers = said.refers.iter().filter_map(|other| self.find(path, other));
        let refers = refers.map(|other| given(&other, self.said(&other, &mut Vec::new())?));
        let refers = refers.collect::<Result<_>>()?;
        Ok(Nearest { own: given(path, said)?, refers })
    }

    /// What the file at `path` says, with what it takes from others.
    fn said(&self, path: &str, seen: &mut Vec<String>) -> Result<Said> {
        if seen.iter().any(|one| one == path) {
            return Ok(Said::default());
        }
        seen.push(path.to_owned());
        let bytes = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        let name = path.rsplit('/').next().unwrap_or(path);
        let own = self.packager.aliases(name, &String::from_utf8_lossy(&bytes));
        let own = own.with_context(|| format!("{path}: fix it, or `ignore` it in arch.spec"))?;
        let Some(Aliasing { extends, refers, base, names, covers }) = own else {
            return Ok(Said::default());
        };
        let Covers { files, include, exclude } = covers;
        let mut said = Said::default();
        for other in extends.iter().filter_map(|other| self.find(path, other)) {
            let other = self.said(&other, seen)?;
            said = other.over(said);
        }
        seen.pop();
        let directory = parent(path).to_owned();
        let own = Said {
            base: base.map(|base| (directory.clone(), base)),
            names: names.map(|names| (directory.clone(), names)),
            files: files.map(|files| (directory.clone(), files)),
            include: include.map(|include| (directory.clone(), include)),
            exclude: exclude.map(|exclude| (directory, exclude)),
            refers: Vec::new(),
        };
        // What it refers to is its own alone.
        Ok(Said { refers, ..own.over(said) })
    }

    /// The file of the project that the one at `path` means by `other`. One of a package from
    /// outside is not here.
    fn find(&self, path: &str, other: &Other) -> Option<String> {
        let here = |path: &String| self.paths.binary_search(path).is_ok();
        match other {
            Other::Beside(paths) => paths.iter().map(|one| along(parent(path), one)).find(here),
            Other::Packaged(names) => names.iter().find_map(|name| {
                let of = self.packages.iter().filter(|one| starts(name, one.called(), "/"));
                let of = of.max_by_key(|one| one.called().len())?;
                let rest = &name[of.called().len()..];
                Some(along(of.directory(), rest)).filter(here)
            }),
        }
    }
}

impl Said {
    /// This, and what it does not say as `other` has it.
    fn over(self, other: Self) -> Self {
        Self {
            base: self.base.or(other.base),
            names: self.names.or(other.names),
            files: self.files.or(other.files),
            include: self.include.or(other.include),
            exclude: self.exclude.or(other.exclude),
            refers: Vec::new(),
        }
    }
}

/// What is `said` for the file at `path`.
fn given(path: &str, said: Said) -> Result<Given> {
    let own = parent(path);
    let from =
        |directory: &str, spot: &Spot| along(if spot.asker { own } else { directory }, &spot.path);
    let base = said.base.map(|(directory, spot)| from(&directory, &spot));
    let names = said.names.into_iter().flat_map(|(directory, names)| {
        // With a base, paths are from that.
        let directory = base.clone().unwrap_or(directory);
        let names = names.into_iter().map(|one| {
            let paths = one.paths.iter().map(|spot| from(&directory, spot)).collect();
            (one.name, paths)
        });
        names.collect::<Vec<_>>()
    });
    let names = names.collect();
    let full = |(directory, paths): (String, Vec<Spot>)| -> Vec<String> {
        paths.iter().map(|path| from(&directory, path)).collect()
    };
    let globs = |all| -> Result<GlobSet> {
        let mut globs = GlobSetBuilder::new();
        for glob in full(all) {
            let glob = GlobBuilder::new(&glob).literal_separator(true).build();
            globs.add(glob.with_context(|| path.to_owned())?);
        }
        Ok(globs.build()?)
    };
    let covers = Covered {
        files: said.files.map(full),
        include: said.include.map(globs).transpose()?,
        exclude: said.exclude.map(globs).transpose()?,
    };
    Ok(Given { directory: own.to_owned(), base, names, covers })
}

#[cfg(test)]
mod tests {
    use super::{Given, Nearest};

    fn named(base: Option<&str>, names: &[(&str, &[&str])]) -> Given {
        let own = |text: &&str| (*text).to_owned();
        let names = names.iter().map(|(name, paths)| (own(name), paths.iter().map(own).collect()));
        Given { base: base.map(str::to_owned), names: names.collect(), ..Given::default() }
    }

    #[test]
    fn the_alias_that_says_most_is_meant() {
        let one = named(
            Some("app"),
            &[
                ("@/*", &["src/*"]),
                ("@/ui/*", &["ui/*", "old/*"]),
                ("@/*.js", &["no/*"]),
                ("@", &["a"]),
            ],
        );
        assert_eq!(one.paths("@/b/c"), ["src/b/c"]);
        assert_eq!(one.paths("@/ui/c"), ["ui/c", "old/c"]);
        // Of two that say as much, the first.
        assert_eq!(one.paths("@/b.js"), ["src/b.js"]);
        assert_eq!(one.paths("@"), ["a"]);
        // Below the base is only what no alias is for.
        assert_eq!(one.paths("b/c"), ["app/b/c"]);
        assert!(named(None, &[]).paths("react").is_empty());
    }

    #[test]
    fn who_covers_a_file_speaks_for_it() {
        let part = |file: &str| {
            let mut part = named(None, &[(file, &[])]);
            part.covers.files = Some(vec![file.to_owned()]);
            part
        };
        let one = Nearest { own: part("own"), refers: vec![part("a"), part("b")] };
        let of =
            |path: &str| one.of(path).iter().map(|it| it.names[0].0.clone()).collect::<String>();
        assert_eq!((of("own"), of("a"), of("b")), ("own".into(), "a".into(), "b".into()));
        assert_eq!(of("none"), "own");
    }
}
