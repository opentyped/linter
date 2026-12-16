use anyhow::Result;
use serde::Deserialize;

/// A model's file, as written in `models/`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// What it is called.
    pub name: String,
    /// What it is for who writes a spec, in a few words.
    about: String,
    /// The vectors of its pieces.
    pub weights: Part,
    /// How a text is taken apart.
    pub words: Part,
    /// How the two are used.
    pub config: Part,
}

/// One of its files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// Where it is.
    pub url: String,
    /// What it is, in hex.
    pub sha256: String,
}

/// The one that is used where nobody names another.
const OWN: &str = include_str!("../../../models/potion.toml");

impl Definition {
    /// The one that is used where nobody names another.
    ///
    /// # Errors
    ///
    /// Never, when this was built as it was tested.
    pub fn own() -> Result<Self> {
        Self::parse(OWN)
    }

    /// Reads a model's file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// What it says of itself, in Markdown.
    #[must_use]
    pub fn about(&self) -> String {
        let Self { name, about, .. } = self;
        format!("`{name}`: {about}.\n\n```kdl\nmodel \"https://…/{name}.toml\"\n```")
    }
}
