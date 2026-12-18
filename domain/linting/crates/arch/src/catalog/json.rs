//! The catalog as a release writes it, in JSON, before its entries are read.

use serde::Deserialize;
use spec::Digest;

use super::example::Example;

/// What is said of a text that is no catalog.
pub(super) const REFUSED: &str = "is no catalog";

/// A release, as its catalog writes it: its version and what it has.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Release {
    /// The release.
    pub(super) version: String,
    /// Its rules and languages.
    pub(super) entries: Vec<Record>,
}

/// A rule or language, as the catalog of a release writes it: a language is of the subject `language`, and has its
/// definition's text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    /// What a spec calls it.
    pub(super) name: String,
    /// What it is about, or `language`.
    pub(super) subject: String,
    /// What a rule says of itself.
    #[serde(default)]
    pub(super) about: String,
    /// What a rule finds in a small repository.
    pub(super) example: Option<Example>,
    /// A language's definition, as its file has it.
    pub(super) definition: Option<String>,
    /// Where its module or file is.
    pub(super) url: String,
    /// What that is, when the release was built with it.
    pub(super) sha256: Option<Digest>,
}
