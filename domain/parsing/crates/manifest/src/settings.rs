//! Names a project has for its own files, as `@/button` for `src/button`: said in a file of its
//! own for all that is below it.

use std::collections::{HashMap, hash_map::Entry};

use anyhow::Result;
use word::path::{above, parent};

use crate::{Ecosystem, Package, Project, config::Config, pattern::Pattern};

/// The alias files of a project that one pack reads, for each kind of them in order, by the
/// directory they are in: where a directory has several of a kind, the first name of the kind.
#[derive(Default)]
pub struct Settings(Vec<HashMap<String, Config>>);

impl Settings {
    /// What those in `project` say that `of` knows. What they name in a package is looked for
    /// among `packages`.
    pub(crate) fn read(of: &Ecosystem, project: Project, packages: &[Package]) -> Result<Self> {
        let kinds =
            of.language.definition.package.as_ref().into_iter().flat_map(|one| &one.aliases);
        let read = |kind: &Vec<String>| {
            let mut all = HashMap::new();
            let paths = kind.iter().flat_map(|name| project.find_named(Pattern::from(&**name)));
            for path in paths {
                let Entry::Vacant(first) = all.entry(parent(path).to_owned()) else { continue };
                first.insert(Config::read(&of.pack, project, packages, path)?);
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
            let speakers = nearest.speakers(path).into_iter();
            let mut found =
                speakers.filter_map(|one| one.paths(text).iter().find_map(|path| find(path)));
            let first = found.next()?;
            found.all(|other| other == first).then_some(first)
        })
    }
}
