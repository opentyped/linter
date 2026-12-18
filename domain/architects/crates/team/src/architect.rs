mod after;
mod clash;
mod condition;
mod conditions;
mod defect;
mod file;
mod glob;
mod globs;
mod lack;
mod name;
mod phase;
mod role;
mod sight;
mod skill;
mod status;
mod template;

use anyhow::Result;
use file::File;

pub(crate) use after::After;
pub(crate) use clash::Clash;
pub(crate) use condition::Condition;
pub(crate) use conditions::Conditions;
pub(crate) use defect::Defect;
pub(crate) use glob::Glob;
pub(crate) use globs::Globs;
pub(crate) use lack::Lack;
pub use name::Name;
pub(crate) use phase::Phase;
pub(crate) use role::Role;
pub(crate) use sight::Sight;
pub(crate) use skill::Skill;
pub(crate) use status::Status;
pub(crate) use template::Template;

/// One member of the team, known by its name.
#[derive(Debug)]
pub(crate) struct Architect {
    /// What it is called.
    pub(crate) name: Name,
    /// What it is for, in a few words.
    pub(crate) purpose: String,
    /// Whom it comes after.
    pub(crate) after: After,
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
        let File { name, purpose, after, changes, reads, skills, done, task } = text.parse()?;
        let (changes, reads) = (Globs::try_from(changes)?, Globs::try_from(reads)?);
        let read = |named: &String| match skill(named) {
            Ok(text) => Ok(Skill::from(text.as_str())),
            Err(error) => Err(Defect::NoSkill(named.clone(), error)),
        };
        let skills = skills.iter().map(read).collect::<Result<_, _>>()?;
        let after = After::read(&name, after)?;
        let role = Role::read(&name, &after, changes, reads, done)?;
        Ok(Self { name, purpose, after, role, task, skills })
    }
}
