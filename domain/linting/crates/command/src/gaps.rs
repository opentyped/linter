//! What is left to describe: what stopslop.spec says of none of the files there are, and what it does not say of them.
//! What Git or the spec ignores is no part of it.

mod counts;
mod extension;
mod fold;
mod hole;
mod imports;
mod languages;
mod layers;
mod section;

use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::{Arch, DATABASE, Linter};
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
        // Keep old project files out of coverage gaps without opening them.
        let own = [Spec::FILE, Lock::FILE, DATABASE, "stopslop/stopslop.accepted"];
        let described = graph.files.iter().filter_map(|file| Some((file, places.get(&file.path)?)));
        let described: Vec<(&File, &[Instance])> =
            described.filter(|(file, _)| !own.contains(&&*file.path)).collect();
        // A directory stands for its files only where it holds nothing else, the spec's own files too.
        let all: Vec<&str> = graph.files.iter().map(|file| file.path.as_str()).collect();
        let mut sections = Hole::sections(spec.layers(), &described, &all);
        sections.extend([
            Section::new(
                "layers that do not `describe` what they are, or how general",
                layers::undescribed(&spec),
            ),
            Section::new("layers with no rule of their own", layers::unchecked(&spec)),
            Section::new("layers where no file is", layers::vacancies(&spec, &places)),
            Section::new(
                "in no language of stopslop.spec",
                languages::missing(described.iter().map(|(file, _)| *file)),
            ),
            Section::new(
                "imported, and by that name neither here nor in a manifest",
                imports::unresolved(&graph),
            ),
            Section::new(
                "of a package here, and which file of it is not known: only its package is",
                imports::unlocated(&graph),
            ),
        ]);
        sections.retain(|section| !section.is_empty());
        Ok(Self(sections.into_iter().map(|section| section.cut(max)).collect()))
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
