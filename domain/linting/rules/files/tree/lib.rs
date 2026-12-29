//! `tree`: check the layout and naming of files and subdirectories throughout a directory tree.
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
//! The path is relative to the repository root or each layer directory. Omit it to start there.
//! List allowed `file` and `directory` names at each level. `any` permits unlisted entries. `again`
//! reuses the parent’s rules recursively, with local entries taking precedence.
//!
//! Each pattern allows one `*` matching nonempty text. The pattern with the most fixed text wins.
//! Ties go to the first entry. For example, `_components` beats `*` and `[...*]` beats `[*]` for
//! `[...slug]`.
//!
//! - `case` sets the naming style and `words` limits the word count for the text matched by `*`.
//!   For `file "*"`, these checks ignore the final extension.
//! - Entries are optional unless marked `required=#true`. One match satisfies the entire entry. To
//!   require several names, put each on a separate required line.
//! - `least` sets the minimum number of immediate files and subdirectories combined.

mod contents;

use std::collections::{BTreeMap, BTreeSet};

use contents::{Contents, Entry};
use sdk::{Context, Finding, Path, Verdict};

/// What may be in a directory, and what the directory around may have, for `again`.
#[derive(Clone, Copy)]
struct Scope<'a> {
    contents: &'a Contents,
    outer: Option<&'a Self>,
}

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, .. } = ctx;
    let words = setting.texts()?;
    let contents = Contents::read(setting)?;
    if contents.again {
        return Err("there is nothing around a `tree` for it to be again".into());
    }
    let below = match words.as_slice() {
        [] => "",
        [path] => path.as_str(),
        _ => return Err("`tree` takes one path".into()),
    };
    let mut found = Vec::new();
    for instance in &area.instances {
        let root = instance.join(below);
        let files = area.files.iter().filter_map(|path| path.inside(&root));
        let files: Vec<&str> = files.collect();
        if files.is_empty() {
            // A layer may have files of its own, beside its directories: the instance is one, with or
            // without what it ends in.
            let is = |path: &Path| text::starts(path.text(), root.text(), ".");
            let is_file = below.is_empty() && area.files.iter().any(is);
            if !is_file {
                found.push(Finding::unmatched(root.text()));
            }
            continue;
        }
        Scope { contents: &contents, outer: None }.check(&root, &files, &mut found);
    }
    Ok(found)
}

impl<'a> Scope<'a> {
    /// Adds what is wrong in `directory`, which has `files`, by their paths from it.
    fn check(&'a self, directory: &Path, files: &[&str], found: &mut Vec<Finding>) {
        let mut directories: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut names: BTreeSet<(&str, bool)> = BTreeSet::new();
        for file in files {
            if let Some((name, rest)) = file.split_once('/') {
                directories.entry(name).or_default().push(rest);
            }
            let name = file.split('/').next().unwrap_or_default();
            names.insert((name, file.contains('/')));
        }
        let at = |name: &str| directory.join(name);
        for (name, is_directory) in &names {
            let Some((entry, scope)) = self.find(name, *is_directory) else {
                if !self.any() {
                    found.push(Finding::stray(&at(name), self.all().join(", ")));
                }
                continue;
            };
            found.extend(entry.misnamed(name).map(|wrong| Finding::at(&at(name), None, wrong)));
            let inside = directories.get(name).map(Vec::as_slice).unwrap_or_default();
            found.extend(entry.scant(inside).map(|scant| Finding::at(&at(name), None, scant)));
            if let (Some(inside), Some(contents)) = (directories.get(name), &entry.contents) {
                let inner = Scope { contents, outer: Some(scope) };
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
                found.push(Finding::at(directory, None, message));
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
