//! `files`: what is in each directory of a layer, or in the root.
//!
//! ```kdl
//! files {
//!     require "Cargo.toml" "src/lib.rs"
//!     only "src" "tests"
//! }
//! ```
//!
//! `require` takes paths of files, `only` names of what is directly inside. What is required is
//! allowed too.

use std::{collections::BTreeSet, path::Path};

use sdk::{Allowed, Config, Finding, Project, Result};

struct Files {
    require: Vec<String>,
    only: Option<Allowed>,
}

impl Files {
    fn read(config: &Config) -> Result<Self> {
        let mut files = Self { require: Vec::new(), only: None };
        let mut only: Option<Vec<String>> = None;
        for child in config.children() {
            match child.name.as_str() {
                "require" => files.require.extend(child.words()?),
                "only" => only.get_or_insert_default().extend(child.words()?),
                other => return Err(format!("`files` takes `require` and `only`, not `{other}`")),
            }
        }
        if files.require.is_empty() && only.is_none() {
            return Err("`files` takes `require`, `only` or both".to_owned());
        }
        files.only = only.map(Allowed::from);
        Ok(files)
    }

    /// Adds what is wrong in `directory`, which has the files `inside`.
    fn look(&mut self, directory: &str, inside: &[&str], found: &mut Vec<Finding>) {
        for missing in self.require.iter().filter(|path| !inside.contains(&path.as_str())) {
            let below = format!("{missing}/");
            let message = if inside.iter().any(|path| path.starts_with(&below)) {
                format!("`{missing}` is a directory: `require` takes files, as `{below}…`")
            } else {
                format!("has no `{missing}`")
            };
            found.push(Finding::new(directory, None, message));
        }
        let Some(only) = &mut self.only else { return };
        let top = |path: &str| path.split('/').next().unwrap_or_default().to_owned();
        let names: BTreeSet<String> = inside.iter().map(|path| top(path)).collect();
        for name in &names {
            let allowed = only.has(|glob| word::matches(glob, name));
            if !allowed && !self.require.iter().any(|path| top(path) == *name) {
                found.push(Finding::stray(
                    &Path::new(directory).join(name).display().to_string(),
                    &only.names,
                ));
            }
        }
    }
}

fn check(config: &Config, project: &Project) -> Result {
    let (mut files, mut found) = (Files::read(config)?, Vec::new());
    for directory in &project.layer.instances {
        // What the layer's path matches may be a file.
        if project.file(directory).exists() {
            if let [first, ..] = files.require.as_slice() {
                let message = format!("is a file: a directory with `{first}` belongs here");
                found.push(Finding::new(directory, None, message));
            }
            continue;
        }
        let prefix = if directory.is_empty() { String::new() } else { format!("{directory}/") };
        let inside = project.files().filter_map(|file| file.path.strip_prefix(&prefix));
        files.look(directory, &inside.collect::<Vec<_>>(), &mut found);
    }
    Ok(found)
}

sdk::rule!(check);
