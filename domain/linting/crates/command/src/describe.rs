use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

use anyhow::{Context as _, Result};
use arch::{
    Arch, Linter, ModuleDescription,
    catalog::{Catalog, Entry, Example},
};
use download::Cache;
use error::{Error as Failure, Kind};
use serde::Serialize;
use spec::Glossary;

/// What each name asked says of itself, in the order asked.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct Descriptions(Vec<Description>);

/// What one name says of itself: a rule, a language, `stopslop.spec`, or a word of it.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = RuleDescription)]
pub struct Description {
    /// The requested rule, language or term.
    pub name: String,
    /// The complete Markdown reported by this source.
    pub about: String,
    /// A bundled rule's recorded input and findings.
    #[schema(required)]
    pub example: Option<Example>,
    /// Provenance or the reason for using a bundled fallback.
    #[schema(required)]
    pub note: Option<String>,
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
    /// Resolve a project module, falling back to the release catalog or spec glossary.
    ///
    /// # Errors
    /// The requested name is unknown or its module failed without a catalog fallback.
    pub fn of(arch: Option<&Arch>, catalog: Option<&Catalog>, name: &str) -> Result<Self> {
        // How a spec is written is asked by its name.
        if Path::new(spec::Spec::FILE).file_name() == Some(name.as_ref()) {
            return Ok(Self::glossary(name, Glossary::default().text().to_owned()));
        }
        let entry = catalog.and_then(|catalog| catalog.get(name).ok());
        // What the rule or language the spec names says of itself, if it names one.
        let named = arch
            .map(|arch| ModuleDescription::read(&Linter::last_locked(arch)?, name))
            .transpose()
            .map(Option::flatten);
        let (about, example, note) = match (named, entry) {
            (Ok(Some(module)), _) => {
                let example = entry
                    .filter(|item| item.sha256.is_some() && item.sha256 == module.rule)
                    .and_then(Entry::example);
                let note = example.map(|_| "Example from the bundled rule.".to_owned());
                (module.about, example, note)
            }
            (Ok(None), Some(entry)) => {
                let note = format!("Install with `stopslop add {name}`.");
                (entry.about(), entry.example(), Some(note))
            }
            (Err(error), Some(entry)) => {
                let why = Failure::from(error).message;
                let note = format!(
                    "Showing the bundled description. The project rule or language could not be read. {why}"
                );
                (entry.about(), entry.example(), Some(note))
            }
            (Err(error), None) => {
                let failure = Failure::from(error);
                if failure.reason.as_deref() == Some(ModuleDescription::UNAVAILABLE_RULE) {
                    return Err(failure.into());
                }
                let Ok(mut term) = Self::word(name) else { return Err(failure.into()) };
                term.note = Some(format!("Showing the spec glossary. {}", failure.message));
                return Ok(term);
            }
            (Ok(None), None) => return Self::word(name),
        };
        Ok(Self { name: name.to_owned(), about, example: example.cloned(), note })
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
        Self { name: name.to_owned(), about, example: None, note: None }
    }
}

/// What it says, its example and what that finds, and whose words these are.
impl Display for Description {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.about)?;
        if let Some(Example { spec, findings }) = &self.example {
            let findings = findings.trim();
            writeln!(f, "\nBundled example\n\n{spec}\n\nFindings\n\n{findings}")?;
        }
        self.note.as_ref().map_or(Ok(()), |hint| writeln!(f, "\n{hint}"))
    }
}
