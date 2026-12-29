//! `files`: require specific files or restrict the contents of a directory.
//!
//! ```kdl
//! files {
//!     require "Cargo.toml" "src/lib.rs"
//!     only "src" "tests"
//! }
//! ```
//!
//! The check runs at the repository root or in each directory matched by a layer. `require` lists
//! exact relative file paths. `only` allows immediate files and directories by name or glob.
//! Required paths are always allowed, so `src/lib.rs` also allows `src` without restricting its
//! other contents.

use std::collections::BTreeSet;

use sdk::{Context, Finding, Path, Refusal, Setting, Verdict, name::Pattern};

/// What each directory must have, and what alone it may.
struct Files {
    /// Paths of files, from the directory.
    require: Vec<String>,
    /// Names of what is directly inside.
    only: Option<Pattern>,
}

impl Files {
    fn read(setting: &Setting) -> Result<Self, Refusal> {
        let mut files = Self { require: Vec::new(), only: None };
        let mut only: Option<Vec<String>> = None;
        for inner in setting.inside() {
            match inner.name() {
                "require" => files.require.extend(inner.texts()?),
                "only" => only.get_or_insert_default().extend(inner.texts()?),
                other => {
                    return Err(format!("`files` takes `require` and `only`, not `{other}`").into());
                }
            }
        }
        if files.require.is_empty() && only.is_none() {
            return Err("`files` takes `require`, `only` or both".into());
        }
        files.only = only.map(Pattern::from);
        Ok(files)
    }

    /// Adds what is wrong in `directory`, which has the files `inside`.
    fn look(&self, directory: &Path, inside: &[&str], found: &mut Vec<Finding>) {
        for missing in self.require.iter().filter(|path| !inside.contains(&path.as_str())) {
            let below = format!("{missing}/");
            let message = if inside.iter().any(|path| path.starts_with(&below)) {
                format!("`{missing}` is a directory: `require` takes files, as `{below}…`")
            } else {
                format!("has no `{missing}`")
            };
            found.push(Finding::at(directory, None, message));
        }
        let Some(only) = &self.only else { return };
        let top = |path: &str| path.split('/').next().unwrap_or_default().to_owned();
        let names: BTreeSet<String> = inside.iter().map(|path| top(path)).collect();
        for name in &names {
            let allowed = only.find(name.as_str()).is_some();
            if !allowed && !self.require.iter().any(|path| top(path) == *name) {
                found.push(Finding::stray(&directory.join(name), only));
            }
        }
    }
}

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let (files, mut found) = (Files::read(setting)?, Vec::new());
    for directory in &area.instances {
        // What the layer's path matches may be a file.
        if repository.file(directory).exists {
            if let [first, ..] = files.require.as_slice() {
                let message = format!("is a file: a directory with `{first}` belongs here");
                found.push(Finding::at(directory, None, message));
            }
            continue;
        }
        let inside = area.files.iter().filter_map(|path| path.inside(directory));
        files.look(directory, &inside.collect::<Vec<_>>(), &mut found);
    }
    Ok(found)
}

sdk::rule!(check);
