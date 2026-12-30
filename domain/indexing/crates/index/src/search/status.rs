use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use anyhow::Result;
use serde::Serialize;
use store::Directory;

use crate::Index;

/// What is indexed.
#[derive(Debug, Serialize)]
pub struct Status {
    /// The directory.
    root: String,
    /// How many files.
    files: usize,
    /// How many of them are tests.
    tests: usize,
    /// What they are written in, and how many in each.
    languages: BTreeMap<String, usize>,
    /// How much is declared in them.
    declared: u32,
    /// Whether it has the model: then it is searched by what a question means, beside its words.
    #[serde(rename = "meaning")]
    model: bool,
}

impl Status {
    /// What is indexed.
    pub(super) fn read(index: &Index) -> Result<Self> {
        let files = index.store.files().find_under(&Directory::default())?;
        let mut languages = BTreeMap::new();
        for language in files.iter().filter_map(|file| file.language.clone()) {
            *languages.entry(language).or_default() += 1;
        }
        Ok(Self {
            languages,
            root: index.root.directory.display().to_string(),
            files: files.len(),
            tests: files.iter().filter(|file| file.test).count(),
            declared: index.store.declarations().count()?,
            model: index.has_model()?,
        })
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { root, files, tests, languages, declared, model } = self;
        writeln!(f, "{root}: {files} files, {tests} of them tests, {declared} things declared")?;
        languages.iter().try_for_each(|(language, count)| writeln!(f, "  {count} {language}"))?;
        let how = if *model {
            "words and meaning"
        } else {
            "words alone. Run `stopslop search init` to install the model."
        };
        writeln!(f, "searched by {how}")
    }
}
