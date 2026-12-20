mod contradiction;
mod defect;
mod file;
mod glob;
mod globs;
mod name;
mod phase;
mod predecessors;
mod role;
mod sight;
mod skill;

use anyhow::Result;
use file::File;

use crate::Template;

pub(crate) use contradiction::Contradiction;
pub(crate) use defect::Defect;
pub(crate) use glob::Glob;
pub(crate) use globs::Globs;
pub use name::Name;
pub(crate) use phase::Phase;
pub(crate) use predecessors::Predecessors;
pub(crate) use role::Role;
pub(crate) use sight::Sight;
pub(crate) use skill::Skill;

/// One member of the team, known by its name.
#[derive(Debug)]
pub struct Architect {
    /// What it is called.
    pub(crate) name: Name,
    /// What it is for, in a few words.
    pub(crate) about: String,
    /// Those it comes after.
    pub(crate) predecessors: Predecessors,
    /// The work it does.
    pub(crate) role: Role,
    /// What it is to do.
    pub(crate) task: Template,
    /// What it should know, in the order it names them.
    pub(crate) skills: Vec<Skill>,
}

impl Architect {
    /// The one written in `text`; `skill` has the text of each skill it names.
    ///
    /// # Errors
    ///
    /// When it is refused.
    pub(crate) fn read(text: &str, skill: impl Fn(&str) -> Result<String>) -> Result<Self, Defect> {
        let File { name, about, after, writes, reads, skills, done, task } = text.parse()?;
        let (writes, reads) = (Globs::try_from(writes)?, Globs::try_from(reads)?);
        let skills =
            skills.iter().map(|name| Skill::read(name, &skill)).collect::<Result<_, _>>()?;
        let predecessors = Predecessors::read(&name, after)?;
        let role = Role::read(&name, &predecessors, writes, reads, done)?;
        Ok(Self { name, about, predecessors, role, task, skills })
    }
}
