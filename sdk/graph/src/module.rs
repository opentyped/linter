//! Where files are as modules: `src/models/wallet.rs` is the module `src/models/wallet`,
//! and `src/models/mod.rs` is `src/models`. A namespace `App\Models` is `App/Models`.

use std::{borrow::Cow, collections::HashMap, iter::successors};

use lang::{Here, Imports, Language};

/// The files of one family of languages by the module they are.
#[derive(Default)]
pub(crate) struct Modules {
    /// A module may be several files: some languages have one be all of a directory.
    files: HashMap<String, Vec<u32>>,
}

/// Where a path leads: the files of one module, and the names left over inside them.
#[derive(Debug)]
pub(crate) struct Place<'a> {
    pub(crate) files: Cow<'a, [u32]>,
    pub(crate) rest: Vec<String>,
}

impl Place<'_> {
    /// Its file: `own`, when that is among them.
    pub(crate) fn file(&self, own: u32) -> u32 {
        if self.files.contains(&own) { own } else { self.files[0] }
    }
}

impl Modules {
    pub(crate) fn insert(&mut self, module: String, file: u32) {
        self.files.entry(module).or_default().push(file);
    }

    /// The files of `module`.
    pub(crate) fn get(&self, module: &str) -> &[u32] {
        self.files.get(module).map_or(&[], Vec::as_slice)
    }

    /// The module of the longest start of `parts` under `base`, at least `least` of them.
    pub(crate) fn find(&self, base: &str, parts: &[String], least: usize) -> Option<Place<'_>> {
        (least..=parts.len()).rev().find_map(|used| {
            let files = self.files.get(&join(base, &parts[..used]))?.as_slice();
            Some(Place { files: files.into(), rest: parts[used..].to_vec() })
        })
    }

    /// What is at `parts` under `base`, then `rest` inside it.
    pub(crate) fn under(
        &self,
        imports: &Imports,
        base: &str,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'_>> {
        let all: Vec<String> = parts.iter().chain(rest).cloned().collect();
        if imports.here == Here::Module {
            // `base` may be a module written inside a file: that file is above it.
            let base = base.split('/').filter(|part| !part.is_empty()).map(str::to_owned);
            return self.find("", &base.chain(all).collect::<Vec<_>>(), 1);
        }
        if imports.here == Here::Namespace {
            return self.find(base, &all, 1);
        }
        if imports.submodules {
            return self.find(base, &all, parts.len());
        }
        let files = self.exact(imports, base, parts)?;
        Some(Place { files: files.into(), rest: rest.to_vec() })
    }

    /// The files of the module at `parts` under `base`, all of them.
    pub(crate) fn exact(&self, imports: &Imports, base: &str, parts: &[String]) -> Option<&[u32]> {
        let exact = |parts: &[String]| {
            let files = Some(self.get(&join(base, parts))).filter(|it| !it.is_empty());
            files.or_else(|| {
                // `../index` is the module `..`, when that is no file beside the directory too.
                let (last, outer) = parts.split_last()?;
                let inner = self.get(&join(base, outer));
                (imports.index.contains(last) && inner.len() == 1).then_some(inner)
            })
        };
        exact(parts).or_else(|| {
            // `./wallet.js` is the module `./wallet`.
            let (last, outer) = parts.split_last()?;
            let stem =
                imports.endings.iter().find_map(|ending| last.strip_suffix(ending.as_str()))?;
            exact(&[outer, &[stem.to_owned()]].concat())
        })
    }
}

/// The module the file at `path` is, in a package of its `namespace`.
pub(crate) fn module(imports: &Imports, path: &str, namespace: Option<&str>) -> String {
    if imports.here == Here::Namespace {
        return namespace.unwrap_or_default().replace(&imports.separator, "/");
    }
    let name = path.rfind('/').map_or(0, |at| at + 1);
    let stem = path[name..].rfind('.').map_or(path, |at| &path[..name + at]);
    let index = imports.index.iter().any(|index| index == "*" || *index == stem[name..]);
    if index { parent(stem).to_owned() } else { stem.to_owned() }
}

/// The module the file at `path` is where it has none of its own, as `wallet.d.ts`.
pub(crate) fn aside(language: &Language, path: &str) -> Option<String> {
    let (stem, extension) = path.rsplit_once('.')?;
    let stem = language.aside().iter().find_map(|aside| stem.strip_suffix(aside.as_str()))?;
    Some(module(language.imports(), &format!("{stem}.{extension}"), None))
}

pub(crate) fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// The directories `path` is in, the nearest first.
pub(crate) fn above(path: &str) -> impl Iterator<Item = &str> {
    successors(Some(parent(path)), |one| (!one.is_empty()).then(|| parent(one)))
}

/// Whether `path` is `directory` or in it.
pub(crate) fn within(directory: &str, path: &str) -> bool {
    let rest = path.strip_prefix(directory);
    directory.is_empty() || rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

pub(crate) fn join(base: &str, parts: &[String]) -> String {
    let base = Some(base).filter(|base| !base.is_empty());
    base.into_iter().chain(parts.iter().map(String::as_str)).collect::<Vec<_>>().join("/")
}

/// `path` from `directory`, its `.` and `..` followed: out of the project too, where nothing is.
pub(crate) fn along(directory: &str, path: &str) -> String {
    let mut parts: Vec<&str> = directory.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/').filter(|part| !matches!(*part, "" | ".")) {
        if part == ".." && parts.last().is_some_and(|last| *last != "..") {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}
