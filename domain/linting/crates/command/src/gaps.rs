//! What is left to describe: what stopslop.spec says of none of the files there are, and what it does not say of them.
//! What Git or the spec ignores is no part of it.

mod counts;
mod directories;
mod extension;
mod hole;
mod imports;
mod languages;
mod layers;
mod section;

use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::{Arch, Linter};
use graph::File;
use host::Repository;
use spec::{Lock, Spec, Stored, layer::Instance};

use self::{hole::Hole, section::Section};

/// What is left to describe, in sections: those that say nothing are left out, and each is cut.
#[derive(Debug)]
pub struct Gaps(Vec<Section>);

impl Gaps {
    /// Those of `arch`, each section of `max` lines at most.
    ///
    /// # Errors
    ///
    /// When it is not locked, or cannot be read.
    pub(crate) fn of(arch: &Arch, max: usize) -> Result<Self> {
        let repository = Linter::locked(arch)?.repository()?;
        let places = repository.places();
        let Repository { spec, graph, .. } = repository;
        let own = [Spec::FILE, Lock::FILE];
        let described = graph.files.iter().filter_map(|file| Some((file, places.get(&file.path)?)));
        let described: Vec<(&File, &[Instance])> =
            described.filter(|(file, _)| !own.contains(&&*file.path)).collect();
        let mut sections = Hole::sections(spec.layers(), &described, &graph.files);
        sections.extend(layers::sections(&spec, &places));
        sections.push(Section::new(
            "in no language of stopslop.spec",
            languages::missing(described.into_iter().map(|(file, _)| file)),
        ));
        sections.extend(imports::sections(&graph));
        Ok(Self(sections.into_iter().filter_map(|s| s.cut(max)).collect()))
    }
}

/// Each section; when there is none, that the spec has a place for all.
impl Display for Gaps {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.0.is_empty() {
            return writeln!(f, "nothing: stopslop.spec has a place for all");
        }
        self.0.iter().try_for_each(|section| write!(f, "{section}"))
    }
}
