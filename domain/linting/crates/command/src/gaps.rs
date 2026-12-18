//! What is left to describe: what arch.spec says of none of the files there are, and what it does not say of them.
//! What Git or the spec ignores is no part of it.

mod counts;
mod ending;
mod entry;
mod hole;
mod imports;
mod layers;
mod max;
mod section;

pub(crate) use max::Max;

use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::{Accepted, Arch, Setup};
use graph::File;
use host::{Layout, Repository};
use spec::{Instance, Lock, Spec, Stored};

use self::{counts::CountMap, ending::Ending, hole::Hole, section::Section};

/// What is left to describe, in sections: those that say nothing are left out, and each is cut.
#[derive(Debug)]
pub struct Gaps(Vec<Section>);

impl Gaps {
    /// Those of `arch`, each section of `max` lines at most.
    ///
    /// # Errors
    ///
    /// When it is not locked, or cannot be read.
    pub(crate) fn of(arch: &Arch, max: Max) -> Result<Self> {
        let Repository { spec, graph, .. } = Setup::locked(arch)?.repository()?;
        // What the spec itself is kept in is nothing to describe.
        let own = [Spec::FILE, Lock::FILE, Accepted::FILE];
        let layout = Layout::new(&spec, &graph);
        let placed = graph.files.iter().zip(&layout);
        let placed: Vec<(&File, &Vec<Instance>)> =
            placed.filter(|(file, _)| !own.contains(&&*file.path)).collect();
        let files: Vec<&File> = placed.iter().map(|(file, _)| *file).collect();
        let mut sections = Hole::sections(spec.layers(), &placed);
        sections.extend([
            Section::new(
                "layers that do not `describe` what they are, or how general",
                layers::undescribed(&spec),
            ),
            Section::new("layers with no rule of their own", layers::unchecked(&spec)),
            Section::new("layers where no file is", layers::vacancies(&spec, &layout)),
            Section::new("in no language of arch.spec", unread(&files)),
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

/// The endings of `files` that no language of the spec reads, on one line; none when there is none.
fn unread<'a>(files: &[&'a File]) -> Option<CountMap<Ending<'a>>> {
    let unread = files.iter().filter(|file| file.language.is_none());
    let endings: CountMap<Ending> = unread.map(|file| Ending::from(file.path.as_str())).collect();
    (!endings.is_empty()).then_some(endings)
}

/// Each section; when there is none, that the spec has a place for all.
impl Display for Gaps {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.0.is_empty() {
            return writeln!(f, "nothing: arch.spec has a place for all");
        }
        self.0.iter().try_for_each(|section| write!(f, "{section}"))
    }
}
