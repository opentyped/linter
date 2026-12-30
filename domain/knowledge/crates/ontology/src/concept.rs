//! A noun or verb keeps its identity when its role in a sentence changes.
use crate::vocabulary;
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
use serde::Serialize;

/// Lexical identity shared by concepts and candidate lookup.
pub use crate::vocabulary::{Sense, norm};

/// A term and its chosen meaning. The paths are rebuilt from the pinned vocabulary.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Concept {
    /// Domain name, with any qualifiers intact.
    pub name: String,
    /// Noun (n) or verb (v).
    pub pos: &'static str,
    /// Every available parent chain, starting at the broadest sense.
    pub paths: Vec<Vec<Sense>>,
    /// Definition of the selected sense. Unclassified terms have none.
    pub gloss: Option<String>,
    /// The matched head noun if only a broader reading is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broader: Option<String>,
}

impl Concept {
    pub(crate) fn id(name: &str, pos: &str, sense: Option<&str>) -> String {
        Sha256::of(format!("{pos}:{}:{}", norm(name), sense.unwrap_or_default()).as_bytes())
            .to_string()
    }

    pub(crate) fn resolve(name: &str, pos: &'static str, sense: Option<&str>) -> Result<Self> {
        let name = norm(name);
        ensure!(!name.is_empty(), "expected a nonempty noun or verb");
        let Some(id) = sense else {
            return Ok(Self { name, pos, paths: vec![], gloss: None, broader: None });
        };
        let vocabulary::Lookup { broader, choices } = vocabulary::Lookup::find(&name, pos)?;
        let selection =
            choices.into_iter().find(|candidate| candidate.id == id).with_context(|| {
                format!(
                    "{id} is not a {pos} sense of {name:?}. Choose a candidate or omit its sense"
                )
            })?;
        Ok(Self { name, pos, paths: selection.paths, gloss: Some(selection.gloss), broader })
    }

    pub(crate) fn depth(&self) -> usize {
        self.paths.first().map_or(1, |path| {
            path.len() + usize::from(path.last().is_some_and(|s| norm(&s.label) != self.name))
        })
    }

    pub(crate) fn at(&self, id: &str, depth: usize) -> Sense {
        if depth == 0 {
            let label = if self.pos == "n" { "Anything" } else { "Any verb" };
            return Sense { id: self.pos.to_owned(), label: label.to_owned() };
        }
        if let Some(path) = self.paths.first()
            && let Some(sense) =
                path.get(depth - 1).or_else(|| path.last().filter(|s| norm(&s.label) == self.name))
        {
            return sense.clone();
        }
        Sense { id: id.to_owned(), label: self.name.clone() }
    }
}
