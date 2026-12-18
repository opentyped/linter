use anyhow::{Context as _, Result, ensure};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use include_dir::{Dir, File};
use serde::Deserialize;

/// What `after` says of one that comes after all the others.
pub(crate) const ALL: &str = "*";

/// What stands for the directory it is given to judge, in what it reads, writes and leaves.
const SUBJECT: &str = "{subject}";

/// One, as written in its file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// What it is called.
    pub name: String,
    /// What it is for, in a few words.
    pub about: String,
    /// Those whose work has to hold before it starts; `*` is all the others, and it sums up what they said.
    #[serde(default)]
    pub after: Vec<String>,
    /// The files it may change, as globs: one that changes none says what is wrong, as notes on the code.
    #[serde(default)]
    pub writes: Vec<String>,
    /// The files it may read, and nothing else, not even with the tools: all of the code when it says none. One
    /// that is to design from what is asked, and not from what there is, reads only what is asked.
    #[serde(default)]
    pub reads: Vec<String>,
    /// What it should know, by the names of its skills.
    #[serde(default)]
    skills: Vec<String>,
    /// When it is done, for one that changes something.
    #[serde(default)]
    pub done: Done,
    /// What it is to do.
    pub brief: String,
}

/// What has to hold for the work of one to be done. It is for the linter to say, and not for who
/// did it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Done {
    /// Files that are there.
    #[serde(default)]
    pub files: Vec<String>,
    /// Rules the spec has a check of.
    #[serde(default)]
    pub rules: Vec<String>,
    /// Whether nothing may be found.
    #[serde(default)]
    pub clean: bool,
}

impl Done {
    /// Whether it says anything: work that only says what is wrong is done when that was said.
    pub(crate) const fn is_held(&self) -> bool {
        self.clean || !self.files.is_empty() || !self.rules.is_empty()
    }
}

/// One, with what it should know.
#[derive(Clone, Debug)]
pub struct Architect {
    /// What its file says.
    pub definition: Definition,
    /// Its skills, read.
    pub knows: Vec<Skill>,
    own: GlobSet,
}

/// Something an architect should know.
#[derive(Clone, Debug)]
pub struct Skill {
    /// All of it, in Markdown.
    pub text: String,
}

impl Definition {
    /// The same, for the directory `subject` of the code, or all of it.
    #[must_use]
    pub fn of(&self, subject: Option<&str>) -> Self {
        let fill = |text: &String| match subject {
            Some(subject) => text.replace(SUBJECT, subject),
            None => text.replace(&format!("{SUBJECT}/"), "").replace(SUBJECT, "."),
        };
        let all = |texts: &[String]| texts.iter().map(fill).collect();
        let mut one = self.clone();
        (one.writes, one.reads, one.done.files) =
            (all(&self.writes), all(&self.reads), all(&self.done.files));
        one.brief = fill(&self.brief);
        one
    }

    /// Whether it comes after all the others, and sums up what they said.
    #[must_use]
    pub fn is_last(&self) -> bool {
        self.after.iter().any(|one| one == ALL)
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

    /// What it does with what it finds, and what its answer is.
    pub(crate) fn ends(&self) -> String {
        let (one, name) = (self, &self.name);
        let list =
            |all: &[String]| all.iter().map(|it| format!("`{it}`")).collect::<Vec<_>>().join(", ");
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
    pub fn parse(text: &str, skill: impl Fn(&str) -> Result<String>) -> Result<Self> {
        let definition: Definition = serde_saphyr::from_str(text)?;
        let Definition { name, done, brief, writes, reads, skills, after, .. } = &definition;
        let held = done.is_held() || writes.is_empty();
        ensure!(held, "`{name}` changes files, and does not say when it is done");
        ensure!(!brief.trim().is_empty(), "`{name}` has nothing to do");
        let mut own = GlobSetBuilder::new();
        for path in writes {
            own.add(GlobBuilder::new(path).literal_separator(true).build()?);
        }
        for path in reads {
            GlobBuilder::new(path).literal_separator(true).build()?;
        }
        let read = |name: &String| {
            let text = skill(name).with_context(|| format!("the skill `{name}`"))?;
            Ok(Skill { text })
        };
        let knows = skills.iter().map(read).collect::<Result<_>>()?;
        let last = definition.is_last();
        ensure!(
            !last || after.len() == 1,
            "`{name}` comes after all the others, and after some by name"
        );
        let sums = !last || writes.is_empty() && reads.is_empty() && !done.is_held();
        ensure!(
            sums,
            "`{name}` sums up what the others said, and changes, reads or says when it is done"
        );
        let notes = !writes.is_empty() || reads.is_empty() && !done.is_held();
        ensure!(
            notes,
            "`{name}` changes nothing, and reads only some files or says when it is done"
        );
        Ok(Self { knows, own: own.build()?, definition })
    }

    /// The one `file` is, which knows what of `skills` it names.
    pub(crate) fn known(file: &File, skills: &Dir) -> Result<Self> {
        let text = |file: &File| file.contents_utf8().map(str::to_owned).context("it is no text");
        let skill =
            |name: &str| text(skills.get_file(format!("{name}.md")).context("it is not there")?);
        Self::parse(&text(file)?, skill).with_context(|| file.path().display().to_string())
    }

    /// Whether what is at `path` is for it to change.
    #[must_use]
    pub fn may_write(&self, path: &str) -> bool {
        self.own.is_match(path)
    }
}
