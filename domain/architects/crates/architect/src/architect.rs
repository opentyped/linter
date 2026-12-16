use anyhow::{Context as _, Result, ensure};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

/// One, as written in its file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// What it is called.
    pub name: String,
    /// What it is for, in a few words.
    pub about: String,
    /// Those whose work has to hold before it starts.
    #[serde(default)]
    pub after: Vec<String>,
    /// The paths its tools show it, as globs.
    reads: Vec<String>,
    /// The files it may change, as globs.
    pub writes: Vec<String>,
    /// The tools of `linter` it has, by name.
    pub tools: Vec<String>,
    /// What it should know, by the names of its skills.
    #[serde(default)]
    skills: Vec<String>,
    /// When it is done.
    pub done: Done,
    /// What it is to do.
    pub brief: String,
}

/// What has to hold for the work of one to be done. It is for the linter to say, and not for who
/// did it.
#[derive(Debug, Deserialize)]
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

/// One, with what it should know.
#[derive(Debug)]
pub struct Architect {
    /// What its file says.
    pub definition: Definition,
    /// Its skills, read.
    pub knows: Vec<Skill>,
    seen: GlobSet,
}

/// Something an architect should know.
#[derive(Debug)]
pub struct Skill {
    /// All of it, in Markdown.
    pub text: String,
}

impl Architect {
    /// Reads the file that is `text`; `skill` has the text of each it names.
    ///
    /// # Errors
    ///
    /// When it is not one, or a skill is not to be had.
    pub fn parse(text: &str, skill: impl Fn(&str) -> Result<String>) -> Result<Self> {
        let definition: Definition = serde_saphyr::from_str(text)?;
        let Definition { name, done, brief, reads, writes, skills, .. } = &definition;
        let checked = done.clean || !done.files.is_empty() || !done.rules.is_empty();
        ensure!(checked, "`{name}` does not say when it is done");
        ensure!(!brief.trim().is_empty(), "`{name}` has nothing to do");
        let mut seen = GlobSetBuilder::new();
        for path in reads.iter().chain(writes) {
            seen.add(GlobBuilder::new(path).literal_separator(true).build()?);
        }
        let read = |name: &String| {
            let text = skill(name).with_context(|| format!("the skill `{name}`"))?;
            Ok(Skill { text })
        };
        let knows = skills.iter().map(read).collect::<Result<_>>()?;
        Ok(Self { knows, seen: seen.build()?, definition })
    }

    /// Whether what is at `path` is for it to see: what it reads, and what it may change.
    #[must_use]
    pub fn sees(&self, path: &str) -> bool {
        self.seen.is_match(path)
    }
}
