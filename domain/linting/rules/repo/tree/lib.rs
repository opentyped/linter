//! `tree`: what is in a directory and all below it, and how that is called.
//!
//! ```kdl
//! tree "app" {
//!     file "page.tsx" "layout.tsx" "route.ts"
//!     directory "_components" { file "*.tsx" case="snake" words=2 }
//!     directory "*" "(*)" case="kebab" { again }
//!     directory "[*]" "[...*]" case="camel" { again }
//! }
//! ```
//!
//! What is not said does not belong there. `again` is all that the directory around says, so a
//! tree may be as deep as it likes; what stands beside `again` comes first. `any` is whatever
//! there is. `case` and `words` are about what `*` stands for, of a file that `*` is all of without its extension, and the most exact name counts:
//! `_components` is not a `*`, and `[...slug]` no `[*]`. What may be there need not be, but with
//! `required=#true`.
//!
//! The path is from the layer's directory; without one, it is that.

mod entry;

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use entry::{Contents, Entry};
use sdk::{Config, Finding, Project, Result};

/// What may be in a directory, and what the directory around may have, for `again`.
#[derive(Clone, Copy)]
struct Scope<'a> {
    contents: &'a Contents,
    outer: Option<&'a Self>,
}

fn check(config: &Config, project: &Project) -> Result {
    let words = config.words()?;
    let contents = Contents::read(config)?;
    if contents.again {
        return Err("there is nothing around a `tree` for it to be again".to_owned());
    }
    let below = match words.as_slice() {
        [] => "",
        [path] => path.as_str(),
        _ => return Err("`tree` takes one path".to_owned()),
    };
    let mut found = Vec::new();
    for instance in &project.layer.instances {
        let parts = [instance.as_str(), below].into_iter().filter(|part| !part.is_empty());
        let root = parts.collect::<Vec<_>>().join("/");
        let files = project.files().filter_map(|file| inside(file.path, &root));
        let files: Vec<&str> = files.collect();
        if files.is_empty() {
            // A layer may have files of its own, beside its directories.
            let is_file = below.is_empty() && project.files().any(|file| is_file(file.path, &root));
            if !is_file {
                found.push(Finding::nowhere(&root));
            }
            continue;
        }
        Scope { contents: &contents, outer: None }.check(&root, &files, &mut found);
    }
    Ok(found)
}

/// Whether the file at `path` is what is called `instance`, with or without what it ends in.
fn is_file(path: &str, instance: &str) -> bool {
    path.strip_prefix(instance).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// `path` from `directory`, when it is in there.
fn inside<'a>(path: &'a str, directory: &str) -> Option<&'a str> {
    if directory.is_empty() { Some(path) } else { path.strip_prefix(directory)?.strip_prefix('/') }
}

impl<'a> Scope<'a> {
    /// Adds what is wrong in `directory`, which has `files`, by their paths from it.
    fn check(&'a self, directory: &str, files: &[&str], found: &mut Vec<Finding>) {
        let mut directories: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut names: BTreeSet<(&str, bool)> = BTreeSet::new();
        for file in files {
            if let Some((name, rest)) = file.split_once('/') {
                directories.entry(name).or_default().push(rest);
            }
            let name = file.split('/').next().unwrap_or_default();
            names.insert((name, file.contains('/')));
        }
        let at = |name: &str| Path::new(directory).join(name).display().to_string();
        for (name, is_directory) in &names {
            let Some((entry, scope)) = self.find(name, *is_directory) else {
                if !self.any() {
                    found.push(Finding::stray(&at(name), &self.all()));
                }
                continue;
            };
            found.extend(entry.misnamed(name).map(|wrong| Finding::new(&at(name), None, wrong)));
            if let Some(inside) = directories.get(name).filter(|_| *is_directory) {
                let inner = Scope { contents: &entry.contents, outer: Some(scope) };
                inner.check(&at(name), inside, found);
            }
        }
        for entry in self.entries().into_iter().filter(|entry| entry.required) {
            // `lib.rs` is no `*.rs` where it has an entry of its own.
            let is = |(name, directory): &(&str, bool)| {
                self.find(name, *directory).is_some_and(|(found, _)| std::ptr::eq(found, entry))
            };
            if !names.iter().any(is) {
                let message = format!("has no {}", entry.said());
                found.push(Finding::new(directory, None, message));
            }
        }
    }

    /// What says most exactly what `name` is, and where that is said.
    fn find(&'a self, name: &str, directory: bool) -> Option<(&'a Entry, &'a Self)> {
        let own = self.contents.entries.iter();
        let own = own.filter_map(|entry| Some((entry.is(name, directory)?, entry)));
        // Of two as exact, the one that is written first.
        let own = own.rev().max_by_key(|(exact, _)| *exact).map(|(_, entry)| (entry, self));
        own.or_else(|| self.around()?.find(name, directory))
    }

    fn around(&self) -> Option<&'a Self> {
        self.outer.filter(|_| self.contents.again)
    }

    fn any(&self) -> bool {
        self.contents.any || self.around().is_some_and(Self::any)
    }

    fn entries(&self) -> Vec<&'a Entry> {
        let around = self.around().map(Self::entries).unwrap_or_default();
        self.contents.entries.iter().chain(around).collect()
    }

    fn all(&self) -> Vec<String> {
        self.entries().into_iter().map(Entry::said).collect()
    }
}

sdk::rule!(check);
