//! `files`: what is in each directory of a layer, or in the root.
//!
//! ```kdl
//! files {
//!     require "Cargo.toml" "src/lib.rs"
//!     only "src" "tests"
//! }
//! ```
//!
//! `require` takes paths, `only` names of what is directly inside. What is required is
//! allowed too.

use std::collections::BTreeSet;

use kit::{Config, Finding, Project, Result, Rule};

struct Files {
    require: Vec<String>,
    only: Option<Vec<String>>,
}

impl Files {
    fn read(config: &Config) -> Result<Self> {
        let mut files = Self { require: Vec::new(), only: None };
        for child in config.children() {
            match child.name.as_str() {
                "require" => files.require.extend(child.words()?),
                "only" => files.only.get_or_insert_default().extend(child.words()?),
                other => return Err(format!("`files` takes `require` and `only`, not `{other}`")),
            }
        }
        Ok(files)
    }

    /// Adds what is wrong in `directory`; the names of `only` that something there has.
    fn check(
        &self,
        directory: &str,
        inside: &[&str],
        found: &mut Vec<Finding>,
    ) -> BTreeSet<String> {
        for missing in self.require.iter().filter(|path| !inside.contains(&path.as_str())) {
            found.push(kit::finding(directory, None, format!("has no `{missing}`")));
        }
        let Some(only) = &self.only else { return BTreeSet::new() };
        let top = |path: &str| path.split('/').next().unwrap_or_default().to_owned();
        let names: BTreeSet<String> = inside.iter().map(|path| top(path)).collect();
        let allowed = |name: &String| {
            only.iter().any(|glob| word::matches(glob, name))
                || self.require.iter().any(|path| top(path) == *name)
        };
        for name in names.iter().filter(|name| !allowed(name)) {
            let path =
                if directory.is_empty() { name.clone() } else { format!("{directory}/{name}") };
            let hint = Some(format!("what may be here: {}", only.join(", ")));
            found.push(Finding {
                hint,
                ..kit::finding(&path, None, "does not belong here".to_owned())
            });
        }
        let needed = |glob: &&String| names.iter().any(|name| word::matches(glob, name));
        only.iter().filter(needed).cloned().collect()
    }
}

impl Rule for Files {
    fn check(config: &Config, project: &Project) -> Result {
        let (files, mut found) = (Self::read(config)?, Vec::new());
        let mut needed = BTreeSet::new();
        for directory in &project.instances {
            let prefix = if directory.is_empty() { String::new() } else { format!("{directory}/") };
            let inside = project.files.iter().filter_map(|path| path.strip_prefix(&prefix));
            needed.extend(files.check(directory, &inside.collect::<Vec<_>>(), &mut found));
        }
        let only = files.only.iter().flatten();
        found.extend(only.filter(|name| !needed.contains(*name)).map(|name| kit::idle(name)));
        Ok(found)
    }
}

kit::rule!(Files);
