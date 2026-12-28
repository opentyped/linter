use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::{Arch, Linter};
use serde::{Serialize, Serializer};
use spec::{
    Path, Spec,
    layer::{Chain, Instance},
    rule::Check,
};

/// Where a file is, or would be: the layers it is in, and what it is held to there. It is asked before the file is
/// written, and need not be there.
#[derive(Debug, Serialize)]
pub struct Placement {
    /// Its path from the root.
    path: String,
    /// The layers it is in, outermost first, each as it encloses it.
    layers: Vec<Enclosure>,
    /// The checks every file is held to, as the spec writes them.
    everywhere: Vec<String>,
    /// Why most rules leave it out, when they do.
    #[serde(rename = "note", skip_serializing_if = "Option::is_none")]
    exemption: Option<Exemption>,
}

/// A layer as it encloses a file: its name, the instance of it the file is in, and what it holds the file to.
#[derive(Debug, Serialize)]
pub(crate) struct Enclosure {
    /// Its name, and how general it is when it says so: `low [std]`.
    #[serde(rename = "layer")]
    name: String,
    /// The directory or file of it the file is in.
    within: String,
    /// The checks written in this layer and in none inside it, as the spec writes them.
    #[serde(rename = "to")]
    checks: Vec<String>,
}

/// Why rules leave a file out.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Exemption {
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
        let (spec, path) = (arch::finished(arch.text())?, arch.root.path(path)?);
        let places = spec.layers().place(&Linter::last_locked(arch)?.file(&path)?);
        let enclosure = |instance: &Instance| Enclosure {
            name: instance.level.map_or_else(
                || instance.layer.to_string(),
                |level| format!("{} [{level}]", instance.layer),
            ),
            within: instance.path.to_string(),
            checks: checks(&spec, &instance.chain()),
        };
        let layers = places.iter().map(enclosure).collect();
        let exemption = Exemption::of(&spec, &Path::from(&*path));
        Ok(Self { layers, everywhere: checks(&spec, &Chain::default()), exemption, path })
    }
}

/// The checks `spec` writes in exactly the layer of `chain`, as it writes them: those of no layer for the top.
fn checks(spec: &Spec, chain: &Chain) -> Vec<String> {
    let here = |check: &&Check| check.chain() == chain;
    spec.checks().iter().filter(here).map(|check| check.text().to_owned()).collect()
}

/// Its path, why rules leave it out, each layer it is in with its checks below it, and those of every file.
impl Display for Placement {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.path)?;
        self.exemption.map_or(Ok(()), |exemption| writeln!(f, "{exemption}"))?;
        if self.layers.is_empty() {
            writeln!(f, "no layer has it")?;
        }
        for Enclosure { name, within, checks } in &self.layers {
            writeln!(f, "in {name}, as {within}:")?;
            checks.iter().try_for_each(|check| writeln!(f, "  {check}"))?;
        }
        writeln!(f, "everywhere:")?;
        self.everywhere.iter().try_for_each(|check| writeln!(f, "  {check}"))
    }
}

impl Exemption {
    /// Why rules leave the file at `path` out, as `spec` has it: no rule looks at it, or else it is test code;
    /// nothing when neither is so.
    fn of(spec: &Spec, path: &Path) -> Option<Self> {
        if spec.ignores().iter().any(|ignore| ignore.globs().holds(path)) {
            return Some(Self::Ignored);
        }
        spec.tests().iter().any(|tests| tests.globs().holds(path)).then_some(Self::Test)
    }
}

impl Display for Exemption {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Ignored => "no rule looks at it",
            Self::Test => "it is test code, which most rules leave out",
        })
    }
}

/// As it is said.
impl Serialize for Exemption {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::{Context as _, Result};
    use arch::Arch;
    use download::Cache;
    use error::{Error as Failure, Kind};

    use super::Placement;

    #[test]
    fn malformed_spec() -> Result<()> {
        let arch = Arch::proposed(Path::new("."), &Cache::locate()?, "\nlayer\n".to_owned())?;
        let error = Placement::of(&arch, "file").err().context("accepted a nameless layer")?;
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::InvalidArgument);
        assert!(failure.message.contains("stopslop.spec:2"), "{failure}");
        Ok(())
    }
}
