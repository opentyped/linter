use std::fmt::{self, Display, Formatter};

use anyhow::{Context as _, Result};
use arch::{Arch, Catalog, Entry, Example};
use serde::{Serialize, Serializer, ser::SerializeStruct as _};
use spec::Glossary;

/// What one name says of itself: a rule, a language, `arch.spec`, or a word of it.
#[derive(Debug)]
pub struct Description {
    /// As it was asked.
    pub name: String,
    /// What it says, in Markdown.
    pub about: String,
    /// What it finds in a small repository, when the release has it.
    pub example: Option<Example>,
    /// Whose words these are.
    pub source: Source,
}

/// Whose words a description is.
#[derive(Debug)]
pub enum Source {
    /// Those of what the spec names, or of arch.spec itself.
    Spec,
    /// The release's, as the spec does not name it.
    Release,
    /// The release's, as what the spec names could not be read, and why.
    Fallback(String),
}

impl Description {
    /// What `name` says of itself: as the spec of `arch` names it, or as the release has it. A spec that does not
    /// read yet is when this is asked most: then it is the release's, and why.
    ///
    /// # Errors
    ///
    /// When it is neither, nor a word of arch.spec; or when what the spec names cannot be read, and the release
    /// has nothing in its place.
    pub(crate) fn of(arch: Option<&Arch>, name: &str) -> Result<Self> {
        // How a spec is written is asked by its name.
        if name == "arch.spec" {
            return Ok(Self::own(name, Glossary::default().text().to_owned()));
        }
        let catalog = Catalog::own()?;
        let entry = catalog.as_ref().and_then(|catalog| catalog.get(name));
        let own = arch.map(|arch| arch::describe(arch, name)).transpose().map(Option::flatten);
        let (about, source) = match (own, entry) {
            (Ok(Some(about)), _) => (about, Source::Spec),
            (Ok(None), Some(entry)) => (entry.about(), Source::Release),
            (Err(error), Some(entry)) => (entry.about(), Source::Fallback(format!("{error:#}"))),
            (Err(error), None) => return Err(error),
            (Ok(None), None) => return Self::word(name),
        };
        let example = entry.and_then(Entry::example).cloned();
        Ok(Self { name: name.to_owned(), about, example, source })
    }

    /// What arch.spec says of `name`, one of the words it is written with.
    fn word(name: &str) -> Result<Self> {
        let about = Glossary::default().about(name).with_context(|| {
            format!("no rule or language, and no word of arch.spec, is called `{name}`")
        })?;
        Ok(Self::own(name, about))
    }

    /// That `name` says `about` of itself, with no example.
    fn own(name: &str, about: String) -> Self {
        Self { name: name.to_owned(), about, example: None, source: Source::Spec }
    }

    /// What there is to know of whose words these are.
    fn note(&self) -> Option<String> {
        match &self.source {
            Source::Spec => None,
            Source::Release => Some(format!("to have it: linter add {}", self.name)),
            Source::Fallback(why) => {
                Some(format!("this is the release's: what the spec names could not be read: {why}"))
            }
        }
    }
}

/// What it says, its example and what that finds, and whose words these are.
impl Display for Description {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.about)?;
        if let Some(Example { spec, findings }) = &self.example {
            let findings = findings.trim();
            writeln!(f, "\nHeld against its example:\n\n{spec}\n\nit finds:\n\n{findings}")?;
        }
        self.note().map_or(Ok(()), |note| writeln!(f, "\n{note}"))
    }
}

/// As it is sent: whose words these are is the note that says so.
impl Serialize for Description {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sent = serializer.serialize_struct("Description", 4)?;
        sent.serialize_field("name", &self.name)?;
        sent.serialize_field("about", &self.about)?;
        sent.serialize_field("example", &self.example)?;
        sent.serialize_field("note", &self.note())?;
        sent.end()
    }
}
