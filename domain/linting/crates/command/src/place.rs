use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::Arch;
use serde::{Serialize, Serializer};
use spec::{Check, Name, Path, Place, Spec};

/// Where a file is, or would be: the layers it is in, and what it is held to there. It is asked before the file is
/// written, and need not be there.
#[derive(Debug, Serialize)]
pub struct Placement {
    /// Its path from the root.
    pub path: String,
    /// The layers it is in, outermost first.
    pub layers: Vec<Layer>,
    /// The checks every file is held to, as the spec writes them.
    pub everywhere: Vec<String>,
    /// What else there is to know of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Note>,
}

/// A layer a file is in.
#[derive(Debug, Serialize)]
pub struct Layer {
    /// Its name, and how general it is when it says so: `low [std]`.
    #[serde(rename = "layer")]
    pub name: String,
    /// The directory or file of it the file is in.
    pub within: String,
    /// The checks written in this layer and in none inside it, as the spec writes them.
    #[serde(rename = "to")]
    pub checks: Vec<String>,
}

/// What else there is to know of a file, beside its layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// The spec ignores it.
    Ignored,
    /// It is test code.
    Test,
}

impl Placement {
    /// Where the file at `path` of `arch` is, as who asks writes it, or would be.
    ///
    /// # Errors
    ///
    /// When the path is outside the repository, or the spec, the lock or a language does not read.
    pub(crate) fn of(arch: &Arch, path: &str) -> Result<Self> {
        let (spec, path) = (arch.spec()?, arch.folder.path(path)?);
        let places = spec.layers().place(&arch::place(arch, &path)?);
        let names: Vec<&Name> = places.iter().map(|place| &place.layer).collect();
        let layer = |(place, depth): (&Place, usize)| Layer {
            name: place.level.map_or_else(
                || place.layer.to_string(),
                |level| format!("{} [{level}]", place.layer),
            ),
            within: place.instance.to_string(),
            checks: checks(&spec, &names[..depth]),
        };
        let layers = places.iter().zip(1..).map(layer).collect();
        let note = Note::of(&spec, &Path::from(&*path));
        Ok(Self { layers, everywhere: checks(&spec, &[]), note, path })
    }
}

/// The checks `spec` writes in exactly the layer of `names`, as it writes them: those of no layer for none.
fn checks(spec: &Spec, names: &[&Name]) -> Vec<String> {
    let here = |check: &&Check| check.chain().names().iter().eq(names.iter().copied());
    spec.checks().iter().filter(here).map(|check| check.text().to_owned()).collect()
}

/// Its path, what else there is to know, each layer it is in with its checks below it, and those of every file.
impl Display for Placement {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.path)?;
        self.note.map_or(Ok(()), |note| writeln!(f, "{note}"))?;
        if self.layers.is_empty() {
            writeln!(f, "no layer has it")?;
        }
        for Layer { name, within, checks } in &self.layers {
            writeln!(f, "in {name}, as {within}:")?;
            checks.iter().try_for_each(|check| writeln!(f, "  {check}"))?;
        }
        writeln!(f, "everywhere:")?;
        self.everywhere.iter().try_for_each(|check| writeln!(f, "  {check}"))
    }
}

impl Note {
    /// What there is to know of the file at `path`, as `spec` has it: that no rule looks at it, or else that it
    /// is test code; nothing when neither is so.
    fn of(spec: &Spec, path: &Path) -> Option<Self> {
        if spec.ignores().iter().any(|one| one.patterns().holds(path)) {
            return Some(Self::Ignored);
        }
        spec.tests().iter().any(|one| one.patterns().holds(path)).then_some(Self::Test)
    }
}

impl Display for Note {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Ignored => "no rule looks at it",
            Self::Test => "it is test code, which most rules leave out",
        })
    }
}

/// As it is said.
impl Serialize for Note {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
