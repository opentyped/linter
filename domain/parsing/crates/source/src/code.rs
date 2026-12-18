use std::{cell::RefCell, collections::BTreeMap, fs, path::Path, sync::Arc};

use anyhow::{Context as _, Error, Result};
use lang::{Declaration, Extract, Kind, Language, Parser, Span};
use manifest::{Package, Packages, Project};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use thread_local::ThreadLocal;
use word::path::within;

use crate::{Cache, Installed, Languages, Modules, tests::Tests};

/// Which files there are, and which are special.
pub struct Paths<'a> {
    /// Every one, from the root, sorted.
    pub all: Vec<String>,
    /// Not looked at, beside what Git ignores.
    pub ignore: &'a (dyn Fn(&str) -> bool + Sync),
    /// Test code as a whole, beside what the languages know as that.
    pub tests: &'a (dyn Fn(&str) -> bool + Sync),
}

/// A codebase, read: what each file says by itself, and what the manifests say together.
#[derive(Default)]
pub struct Code {
    /// Sorted by path.
    pub files: Vec<Parsed>,
    /// Its packages.
    pub packages: Packages,
    /// What it was read in.
    pub languages: Vec<Arc<Language>>,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
}

/// A file, read.
#[derive(Default)]
pub struct Parsed {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; none when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// What is in it.
    pub extract: Extract,
}

impl Code {
    /// All of `files` under `root` that was written there, in the languages a program knows by itself: what
    /// those are read with is had from `cache`.
    ///
    /// # Errors
    ///
    /// When a file cannot be read, or a manifest is none.
    pub fn of(root: &Path, mut files: Vec<String>, cache: &Cache) -> Result<Self> {
        // A repository in this one is another.
        files.retain(|path| !path.ends_with('/'));
        let (root_path, locked) = (root.to_owned(), BTreeMap::new());
        let modules = Modules { root: root_path, cache: cache.clone(), locked };
        let languages = Languages::known(&modules, &files)?;
        let installed = Installed::among(root, &files, &languages.all);
        let ignore = |path: &str| installed.iter().any(|one| within(&one.directory, path));
        Self::read(root, &languages, Paths { all: files, ignore: &ignore, tests: &|_| false })
    }

    /// All of `paths` under `root`, read in `languages` on every core.
    ///
    /// # Errors
    ///
    /// When a file cannot be read, or a manifest is none.
    pub fn read(root: &Path, languages: &Languages, paths: Paths) -> Result<Self> {
        let Paths { all, ignore, tests } = paths;
        let (paths, ignored): (Vec<String>, _) = all.into_iter().partition(|path| !ignore(path));
        let packages = Packages::read(Project { root, paths: &paths }, &languages.packs)?;
        let known = Tests::of(&languages.all, &paths)?;
        let tests = |path: &str| tests(path) || known.has(path);
        // A grammar takes longer to load than most files to read: each thread loads it once.
        let scanners = ThreadLocal::new();
        let scanner = || {
            let parser = Parser::new(&languages.engine)?;
            let scanner = Scanner::new(parser, root, &languages.all, &packages.all, &tests);
            Ok::<_, Error>(RefCell::new(scanner))
        };
        let read = |path: &String| scanners.get_or_try(scanner)?.borrow_mut().read(path);
        let read: Vec<_> = paths.par_iter().map(read).collect();
        drop(scanners);
        // The first that fails is told of, and not whichever was read first.
        let files = read.into_iter().collect::<Result<_>>()?;
        Ok(Self { files, packages, languages: languages.all.clone(), ignored })
    }
}

/// Reads files, one at a time.
struct Scanner<'a> {
    root: &'a Path,
    languages: &'a [Arc<Language>],
    packages: &'a [Package],
    tests: &'a (dyn Fn(&str) -> bool + Sync),
    parser: Parser,
}

impl<'a> Scanner<'a> {
    const fn new(
        parser: Parser,
        root: &'a Path,
        languages: &'a [Arc<Language>],
        packages: &'a [Package],
        tests: &'a (dyn Fn(&str) -> bool + Sync),
    ) -> Self {
        Self { root, languages, packages, tests, parser }
    }

    fn read(&mut self, path: &String) -> Result<Parsed> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
        let language = self.languages.iter().find(|language| language.speaks(extension));
        let is_test = (self.tests)(path);
        let file = Parsed { path: path.clone(), test: is_test, ..Parsed::default() };
        let Some(language) = language else {
            // A manifest is a node too: its dependencies are named from it.
            let package = self.packages.iter().find(|package| package.path == *path);
            let node = package.map(|package| {
                Declaration::new(
                    Kind::File,
                    package.manifest.name.as_deref().unwrap_or_default(),
                    Span::default(),
                )
            });
            let extract = Extract { nodes: node.into_iter().collect(), ..Extract::default() };
            return Ok(Parsed { extract, ..file });
        };
        if self.root.join(path).is_symlink() {
            // What it leads to is read where it is, or is not the repository's.
            let extract = Extract { broken: Some(0), ..Extract::default() };
            return Ok(Parsed { extract, ..file });
        }
        let bytes = fs::read(self.root.join(path)).with_context(|| path.clone())?;
        let text = String::from_utf8_lossy(&bytes);
        let extract = self.parser.read(language, name, &text).with_context(|| path.clone())?;
        Ok(Parsed { language: Some(Arc::clone(language)), extract, ..file })
    }
}
