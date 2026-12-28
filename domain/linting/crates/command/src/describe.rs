use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

use anyhow::{Context as _, Result};
use arch::{
    Arch, Linter,
    catalog::{Catalog, Entry, Example},
};
use download::Cache;
use error::{Error as Failure, Kind};
use serde::{Serialize, Serializer, ser::SerializeStruct as _};
use spec::Glossary;

/// What each name asked says of itself, in the order asked.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct Descriptions(Vec<Description>);

/// What one name says of itself: a rule, a language, `stopslop.spec`, or a word of it.
#[derive(Debug)]
pub(crate) struct Description {
    /// As it was asked.
    name: String,
    /// What it says, in Markdown.
    about: String,
    /// What it finds in a small repository, when the release has it.
    example: Option<Example>,
    /// Whose words these are.
    origin: Origin,
}

/// Whose words a description is.
#[derive(Debug)]
pub(crate) enum Origin {
    /// Those of what the spec names, or of stopslop.spec itself.
    Spec,
    /// The release's: as the spec does not name it, or as what the spec names could not be read, and why.
    Release(Option<String>),
}

impl Descriptions {
    /// What each of `names` says of itself, in the repository `directory` is in, or where there is none: one of
    /// the release can be asked before there is a spec. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When one of them cannot be described.
    pub(crate) fn of(directory: &Path, cache: &Cache, names: &[String]) -> Result<Self> {
        let (arch, catalog) = (Arch::find(directory, cache)?, Catalog::own()?);
        let one = |name: &String| Description::of(arch.as_ref(), catalog.as_ref(), name);
        names.iter().map(one).collect::<Result<_>>().map(Self)
    }
}

/// Each, one after the other.
impl Display for Descriptions {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.iter().try_for_each(|description| write!(f, "{description}"))
    }
}

impl Description {
    /// What `name` says of itself: as the spec of `arch` names it, or as the release of `catalog` has it. A spec
    /// that does not read yet is when this is asked most: then it is the release's, and why.
    ///
    /// # Errors
    ///
    /// When it is neither, nor a word of stopslop.spec; or when what the spec names cannot be read, and the release
    /// has nothing in its place.
    fn of(arch: Option<&Arch>, catalog: Option<&Catalog>, name: &str) -> Result<Self> {
        // How a spec is written is asked by its name.
        if Path::new(spec::Spec::FILE).file_name() == Some(name.as_ref()) {
            return Ok(Self::glossary(name, Glossary::default().text().to_owned()));
        }
        let entry = catalog.and_then(|catalog| catalog.get(name).ok());
        // What the rule or language the spec names says of itself, if it names one.
        let named = arch
            .map(|arch| Linter::last_locked(arch)?.describe(name))
            .transpose()
            .map(Option::flatten);
        let (about, origin) = match (named, entry) {
            (Ok(Some(about)), _) => (about, Origin::Spec),
            (Ok(None), Some(entry)) => (entry.about(), Origin::Release(None)),
            (Err(error), Some(entry)) => {
                (entry.about(), Origin::Release(Some(Failure::from(error).message)))
            }
            (Err(error), None) => return Err(error),
            (Ok(None), None) => return Self::word(name),
        };
        let example = entry.and_then(Entry::example).cloned();
        Ok(Self { name: name.to_owned(), about, example, origin })
    }

    /// What stopslop.spec says of `name`, one of the words it is written with.
    fn word(name: &str) -> Result<Self> {
        let about = Glossary::default().about(name).with_context(|| {
            Kind::NotFound.message(format!(
                "no rule or language, and no word of stopslop.spec, is called `{name}`"
            ))
        })?;
        Ok(Self::glossary(name, about))
    }

    /// That stopslop.spec says `about` of `name`, which is itself or one of its words.
    fn glossary(name: &str, about: String) -> Self {
        Self { name: name.to_owned(), about, example: None, origin: Origin::Spec }
    }

    /// What to do, or why the words are the release's, when they are.
    fn hint(&self) -> Option<String> {
        match &self.origin {
            Origin::Spec => None,
            Origin::Release(None) => Some(format!("to have it: stopslop add {}", self.name)),
            Origin::Release(Some(why)) => {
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
        self.hint().map_or(Ok(()), |hint| writeln!(f, "\n{hint}"))
    }
}

/// As it is sent: whose words these are is said by its hint, under `note`.
impl Serialize for Description {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sent = serializer.serialize_struct("Description", 4)?;
        sent.serialize_field("name", &self.name)?;
        sent.serialize_field("about", &self.about)?;
        sent.serialize_field("example", &self.example)?;
        sent.serialize_field("note", &self.hint())?;
        sent.end()
    }
}
