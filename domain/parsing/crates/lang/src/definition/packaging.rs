//! How a language's packages are written down.

use std::fmt;

use hash::Sha256;
use serde::Deserialize;

use super::digest;

/// How its packages are known.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packaging {
    /// What the file is called that makes a directory a package, when there is one; `*` is any text.
    pub manifest: Option<String>,
    /// What the file is called that says which packages are worked on together, when that is not
    /// in a manifest.
    pub workspace: Option<String>,
    /// What the files are called that have names for files of the project, for what is below each:
    /// in a list, one stands for another; what one list has comes before the next.
    #[serde(default)]
    pub aliases: Vec<Vec<String>>,
    /// What reads them: the URL of a WASM module, or its path from the language's file.
    pub module: String,
    /// What that is: needed when it is not here.
    #[serde(default, deserialize_with = "digest::written")]
    pub sha256: Option<Sha256>,
    /// The packages that come with the language, which no manifest names and no code but their own may be:
    /// what a path starting with one is of. `std`.
    #[serde(default)]
    pub library: Vec<String>,
    /// Accept a matching distribution name as evidence of a declared import.
    /// A different import name cannot prove that a distribution is unused.
    #[serde(default)]
    pub distribution_names: bool,
}

impl Packaging {
    /// What is said of a language whose packages nothing says.
    pub(crate) const UNKNOWN: &str =
        "Nothing says what its packages are: what is from outside is unknown.";
}

impl fmt::Display for Packaging {
    /// Where its packages are read from, and its library, for who writes a spec.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.manifest, &self.workspace) {
            (Some(manifest), Some(workspace)) => {
                write!(f, "Its packages are read from `{manifest}` and `{workspace}`.")?;
            }
            (Some(manifest), None) => write!(f, "Its packages are read from `{manifest}`.")?,
            (None, _) => f.write_str(Self::UNKNOWN)?,
        }
        let library: Vec<String> = self.library.iter().map(|name| format!("`{name}`")).collect();
        if !library.is_empty() {
            write!(f, "\nIt has {} itself: what is of it is no project's.", library.join(", "))?;
        }
        Ok(())
    }
}
