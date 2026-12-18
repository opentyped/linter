mod file;
mod phase;
mod role;
mod sight;
mod waits;

use anyhow::{Context as _, Result};
use include_dir::{Dir, File};

pub(crate) use phase::Phase;
pub(crate) use role::Role;
pub(crate) use sight::Sight;
pub(crate) use waits::Waits;

use crate::{Defect, Name, Path, Refusal, Skill, Template};

/// One member of the team, known by its name.
#[derive(Debug)]
pub(crate) struct Architect {
    /// What it is called.
    pub(crate) name: Name,
    /// What it is for, in a few words.
    pub(crate) purpose: String,
    /// Whom it comes after.
    pub(crate) waits: Waits,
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
        let file::File { name, about, after, writes, reads, skills, done, brief } =
            file::File::read(text)?;
        let read = |skill_name: &String| match skill(skill_name) {
            Ok(text) => Ok(Skill::from(text.as_str())),
            Err(error) => Err(Defect::NoSkill(skill_name.clone(), error)),
        };
        let skills = skills.iter().map(read).collect::<Result<_, _>>()?;
        let waits = Waits::read(&name, after)?;
        let role = Role::read(&name, &waits, writes, reads, done)?;
        Ok(Self { name, purpose: about, waits, role, task: brief, skills })
    }

    /// The one `file` is, which knows what of `skills` it names.
    pub(crate) fn known(file: &File, skills: &Dir) -> Result<Self, Refusal> {
        let text = |file: &File| file.contents_utf8().map(str::to_owned).context("it is no text");
        let skill =
            |name: &str| text(skills.get_file(format!("{name}.md")).context("it is not there")?);
        let path = Path::from(&*file.path().display().to_string());
        let invalid = |defect| Refusal::Invalid(path.clone(), defect);
        Self::read(&text(file).map_err(|error| invalid(Defect::Unreadable(error)))?, skill)
            .map_err(invalid)
    }
}
