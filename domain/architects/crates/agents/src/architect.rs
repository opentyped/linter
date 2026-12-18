use anyhow::{Context as _, Result};
use include_dir::{Dir, File};
use serde::Deserialize;

use crate::{Condition, Defect, Name, Path, Refusal, Skill, Subject, Template};

/// What `after` says of one that comes after all the others.
pub(crate) const ALL: &str = "*";

/// One, as written in its file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    /// What it is called.
    pub(crate) name: Name,
    /// What it is for, in a few words.
    pub(crate) about: String,
    /// Those whose work has to hold before it starts; `*` is all the others, and it sums up what they said.
    #[serde(default)]
    pub(crate) after: Vec<Name>,
    /// The files it may change, as globs: one that changes none says what is wrong, as notes on the code.
    #[serde(default)]
    pub(crate) writes: Vec<Template>,
    /// The files it may read, and nothing else, not even with the tools: all of the code when it says none. One
    /// that is to design from what is asked, and not from what there is, reads only what is asked.
    #[serde(default)]
    pub(crate) reads: Vec<Template>,
    /// What it should know, by the names of its skills.
    #[serde(default)]
    skills: Vec<String>,
    /// When it is done, for one that changes something.
    #[serde(default, deserialize_with = "Condition::read")]
    pub(crate) done: Vec<Condition>,
    /// What it is to do.
    pub(crate) brief: Template,
}

/// One, with what it should know.
#[derive(Clone, Debug)]
pub(crate) struct Architect {
    /// What its file says.
    pub(crate) definition: Definition,
    /// Its skills, read.
    pub(crate) knows: Vec<Skill>,
}

impl Definition {
    /// Whether it comes after all the others, and sums up what they said.
    #[must_use]
    pub(crate) fn is_last(&self) -> bool {
        self.after.iter().any(|one| one.as_ref() == ALL)
    }

    /// Where it is in the work: those that change files first, those that note next, those that sum up last.
    pub(crate) fn phase(&self) -> u8 {
        if !self.writes.is_empty() {
            0
        } else if self.is_last() {
            2
        } else {
            1
        }
    }

    /// What it does with what it finds, and what its answer is, of `subject`.
    pub(crate) fn ends(&self, subject: &Subject) -> String {
        let (one, name) = (self, &self.name);
        let list = |all: &[Template]| {
            all.iter().map(|it| format!("`{}`", it.render(subject))).collect::<Vec<_>>().join(", ")
        };
        if one.is_last() {
            "You change nothing, and note nothing. Your answer is the report: for whoever has not seen this code, \
             short, and what you say is in the notes."
                .to_owned()
        } else if one.writes.is_empty() {
            format!(
                "You change nothing. What you find you say with `note`, signed `by` \"{name}\", on the very thing it is \
                 about: what is wrong, why that matters, and how to fix it, in two or three sentences. Whoever works on \
                 that code next reads it there. Say only what you have looked at, and nothing twice: what you noted \
                 here before is forgotten, as you look again.\n\nYour \
                 answer, when you are done: how many notes you left, and the sentences your work ends with."
            )
        } else if !one.reads.is_empty() {
            let own = list(&one.writes);
            format!(
                "You write {own}, and nothing else. Nobody answers questions while you work: where you would have \
                 to ask, decide.\n\nYour answer, when you are done: what you wrote, in a few sentences."
            )
        } else {
            let own = list(&one.writes);
            format!(
                "You may change {own}, and nothing else. What else should change is a proposal, for the person. \
                 Nobody answers questions while you work: where you would have to ask, take what is easiest to undo, \
                 and say so.\n\nYour answer, when you are done: what you changed, line by line, what you would have \
                 asked, and whether `check` is clean."
            )
        }
    }
}

impl Architect {
    /// Reads the file that is `text`; `skill` has the text of each it names.
    ///
    /// # Errors
    ///
    /// When it is not one, or a skill is not to be had.
    pub(crate) fn parse(
        text: &str,
        skill: impl Fn(&str) -> Result<String>,
    ) -> Result<Self, Defect> {
        let definition: Definition =
            serde_saphyr::from_str(text).map_err(|error| Defect::Unreadable(error.into()))?;
        let Definition { name, done, brief, writes, reads, skills, after, .. } = &definition;
        let require = |is: bool, defect: fn(Name) -> Defect| {
            if is { Ok(()) } else { Err(defect(name.clone())) }
        };
        require(!done.is_empty() || writes.is_empty(), Defect::NotDone)?;
        require(!brief.to_string().trim().is_empty(), Defect::Idle)?;
        for path in writes.iter().chain(reads) {
            path.glob().map_err(Defect::BadGlob)?;
        }
        let read = |name: &String| match skill(name) {
            Ok(text) => Ok(Skill::from(text.as_str())),
            Err(error) => Err(Defect::NoSkill(name.clone(), error)),
        };
        let knows = skills.iter().map(read).collect::<Result<_, _>>()?;
        let last = definition.is_last();
        let contradiction = |is: bool, why: &str| {
            if is { Ok(()) } else { Err(Defect::Contradiction(format!("`{name}` {why}"))) }
        };
        contradiction(
            !last || after.len() == 1,
            "comes after all the others, and after some by name",
        )?;
        contradiction(
            !last || writes.is_empty() && reads.is_empty() && done.is_empty(),
            "sums up what the others said, and changes, reads or says when it is done",
        )?;
        contradiction(
            !writes.is_empty() || reads.is_empty() && done.is_empty(),
            "changes nothing, and reads only some files or says when it is done",
        )?;
        Ok(Self { definition, knows })
    }

    /// The one `file` is, which knows what of `skills` it names.
    pub(crate) fn known(file: &File, skills: &Dir) -> Result<Self, Refusal> {
        let text = |file: &File| file.contents_utf8().map(str::to_owned).context("it is no text");
        let skill =
            |name: &str| text(skills.get_file(format!("{name}.md")).context("it is not there")?);
        let path = Path::from(&*file.path().display().to_string());
        let invalid = |defect| Refusal::Invalid(path.clone(), defect);
        Self::parse(&text(file).map_err(|error| invalid(Defect::Unreadable(error)))?, skill)
            .map_err(invalid)
    }
}
