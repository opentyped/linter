use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use serde::Serialize;

/// What is indexed.
#[derive(Debug, Serialize)]
pub struct Status {
    /// The directory.
    pub(crate) root: String,
    /// How many files.
    pub(crate) files: usize,
    /// How many of them are tests.
    pub(crate) tests: usize,
    /// What they are written in, and how many in each.
    pub(crate) languages: BTreeMap<String, usize>,
    /// How much is declared in them.
    pub(crate) declared: u32,
    /// Whether it has the model: then it is searched by what a question means, beside its words.
    #[serde(rename = "meaning")]
    pub(crate) model: bool,
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { root, files, tests, languages, declared, model } = self;
        writeln!(f, "{root}: {files} files, {tests} of them tests, {declared} things declared")?;
        languages.iter().try_for_each(|(language, count)| writeln!(f, "  {count} {language}"))?;
        let how = if *model { "words and meaning" } else { "words alone: `init` gets the model" };
        writeln!(f, "searched by {how}")
    }
}
