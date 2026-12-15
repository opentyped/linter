//! Names a project has for its own files, as `@/button` for `src/button`: said in a file of its
//! own, as `tsconfig.json`, for all that is below it.

use std::{collections::HashMap, fs, path::Path};

use anyhow::{Context as _, Result};
use packager::{Alias, Aliasing, Packager};

use crate::module::{along, parent};

/// What each directory that has such a file says, by its path.
#[derive(Default)]
pub(crate) struct Aliases(HashMap<String, Vec<Given>>);

/// What one file says, with what it takes from others. Paths are from the root.
#[derive(Clone, Default)]
struct Given {
    /// Where every name is looked for that is no alias.
    base: Option<String>,
    /// The directory the paths of `names` are from, when `base` does not say it.
    directory: String,
    names: Vec<Alias>,
}

/// Reads the files under `root`, of which the project has `paths`.
struct Reader<'a> {
    packager: &'a Packager,
    root: &'a Path,
    paths: &'a [String],
    /// What the files are called, the first before others beside it.
    called: &'a [String],
}

impl Aliases {
    pub(crate) fn read(
        packager: &Packager,
        root: &Path,
        paths: &[String],
        called: &[String],
    ) -> Result<Self> {
        let reader = Reader { packager, root, paths, called };
        let mut all = HashMap::new();
        for name in called {
            let named = |path: &&String| path.rsplit('/').next() == Some(name);
            for path in paths.iter().filter(named) {
                if !all.contains_key(parent(path)) {
                    all.insert(parent(path).to_owned(), reader.whole(path)?);
                }
            }
        }
        Ok(Self(all))
    }

    /// What `text`, named in the file at `path`, is: of what `find` has at the paths it may be at.
    /// Where several files say it, and not the same, it is not known.
    pub(crate) fn find<T: PartialEq>(
        &self,
        path: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let mut directory = parent(path);
        let nearest = loop {
            match self.0.get(directory) {
                Some(given) => break given,
                None if directory.is_empty() => return None,
                None => directory = parent(directory),
            }
        };
        let mut found =
            nearest.iter().filter_map(|given| given.paths(text).iter().find_map(|path| find(path)));
        let first = found.next()?;
        found.all(|other| other == first).then_some(first)
    }
}

impl Given {
    /// Where `text` may be, the first that is there counts: as the alias that says most of it has
    /// it, and then below `base`.
    fn paths(&self, text: &str) -> Vec<String> {
        let exact = self.names.iter().find(|one| one.name == text).map(|one| (one, ""));
        let most = || {
            let fits = self.names.iter().filter_map(|one| {
                let (before, after) = one.name.split_once('*')?;
                let rest = text.strip_prefix(before)?.strip_suffix(after)?;
                Some((before.len(), one, rest))
            });
            fits.max_by_key(|(length, ..)| *length).map(|(_, one, rest)| (one, rest))
        };
        let from = self.base.as_ref().unwrap_or(&self.directory);
        let named = exact.or_else(most).into_iter().flat_map(|(one, rest)| {
            one.paths.iter().map(move |path| along(from, &path.replacen('*', rest, 1)))
        });
        named.chain(self.base.iter().map(|base| along(base, text))).collect()
    }
}

impl Reader<'_> {
    /// What the file at `path` says; when it only refers to others, what each of those does.
    fn whole(&self, path: &str) -> Result<Vec<Given>> {
        let Some((own, refers)) = self.given(path, &mut Vec::new())? else { return Ok(Vec::new()) };
        if !own.names.is_empty() || own.base.is_some() {
            return Ok(vec![own]);
        }
        let others = refers.iter().filter_map(|other| self.beside(path, other));
        let others = others.map(|other| self.given(&other, &mut Vec::new()));
        let others = others.collect::<Result<Vec<_>>>()?;
        Ok(others.into_iter().flatten().map(|(other, _)| other).collect())
    }

    /// What the file at `path` says, with what it takes from others, and which it refers to.
    /// Nothing when it does not read: then what is named by it is found nowhere, and said to be.
    fn given(&self, path: &str, seen: &mut Vec<String>) -> Result<Option<(Given, Vec<String>)>> {
        if seen.iter().any(|one| one == path) {
            return Ok(None);
        }
        seen.push(path.to_owned());
        let bytes = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        let text = String::from_utf8_lossy(&bytes);
        let Some(said) = self.packager.aliases(&text) else { return Ok(None) };
        let Aliasing { extends, refers, base, names } = said;
        let mut given = Given::default();
        for other in extends.iter().filter_map(|other| self.beside(path, other)) {
            let Some((other, _)) = self.given(&other, seen)? else { continue };
            given.base = other.base.or(given.base);
            if !other.names.is_empty() {
                (given.directory, given.names) = (other.directory, other.names);
            }
        }
        seen.pop();
        given.base = base.map(|base| along(parent(path), &base)).or(given.base);
        if let Some(names) = names {
            (given.directory, given.names) = (parent(path).to_owned(), names);
        }
        Ok(Some((given, refers)))
    }

    /// The file of the project that the one at `path` calls `other`: with or without its ending, or
    /// the directory it is in. One of a package from outside is not here.
    fn beside(&self, path: &str, other: &str) -> Option<String> {
        if !other.starts_with('.') {
            return None;
        }
        let at = along(parent(path), other);
        let inside = self.called.iter().map(|name| along(&at, name));
        let mut all = [at.clone(), format!("{at}.json")].into_iter().chain(inside);
        all.find(|path| self.paths.binary_search(path).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use packager::Alias;

    use super::{Aliases, Given};

    fn given(base: Option<&str>, names: &[(&str, &[&str])]) -> Given {
        let names = names.iter().map(|(name, paths)| Alias {
            name: (*name).to_owned(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        });
        let base = base.map(str::to_owned);
        Given { base, directory: "web".to_owned(), names: names.collect() }
    }

    #[test]
    fn the_alias_that_says_most_is_meant() {
        let one =
            given(None, &[("@/*", &["./src/*"]), ("@/ui/*", &["ui/*", "old/*"]), ("@", &["a"])]);
        assert_eq!(one.paths("@/b/c"), ["web/src/b/c"]);
        assert_eq!(one.paths("@/ui/c"), ["web/ui/c", "web/old/c"]);
        assert_eq!(one.paths("@"), ["web/a"]);
        assert!(one.paths("react").is_empty());
        assert_eq!(given(Some("app"), &[("@/*", &["b/*"])]).paths("@/c"), ["app/b/c", "app/@/c"]);
    }

    #[test]
    fn two_that_do_not_agree_say_nothing() {
        let (src, lib) = (given(None, &[("@/*", &["src/*"])]), given(None, &[("@/*", &["lib/*"])]));
        let found = |all: Vec<Given>| {
            let all = Aliases([("web".to_owned(), all)].into());
            all.find("web/deep/a.ts", "@/b", |path| Some(path.to_owned()))
        };
        assert_eq!(found(vec![src.clone(), src.clone()]).as_deref(), Some("web/src/b"));
        assert_eq!(found(vec![src, lib]), None);
    }
}
