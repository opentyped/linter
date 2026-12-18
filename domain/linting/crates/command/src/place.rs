//! Where a file belongs, and what it is held to there: asked before it is written.

use std::fmt::{self, Display, Formatter};

use anyhow::Result;
use arch::Arch;
use serde::Serialize;
use spec::{Check, Name, Path};

use crate::overview::shown;

/// Where a file belongs.
#[derive(Debug, Serialize)]
pub struct Placed {
    /// Its path from the root.
    pub path: String,
    /// The layers it is in, outermost first.
    pub layers: Vec<Held>,
    /// What every file is held to, as the spec has it.
    pub everywhere: Vec<String>,
    /// What else there is to know.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<&'static str>,
}

/// A layer it is in.
#[derive(Debug, Serialize)]
pub struct Held {
    /// What that is called, and how general it is.
    pub layer: String,
    /// The directory or file of it.
    pub within: String,
    /// What it is held to there, as the spec has it.
    pub to: Vec<String>,
}

/// The layers of what is at `path`, or would be, and the checks of each.
pub(crate) fn answer(arch: &Arch, path: &str) -> Result<Placed> {
    let (spec, path) = (arch.kept.spec()?, arch.folder.path(path)?);
    let places = spec.layers().place(&arch.equipment(&arch.kept.last()?)?.file(&path)?);
    let names: Vec<&str> = places.iter().map(|place| place.layer.as_str()).collect();
    let checks = |depth: usize| -> Vec<String> {
        let here = |check: &&Check| {
            check.chain().names().iter().map(Name::as_str).eq(names[..depth].iter().copied())
        };
        spec.checks().iter().filter(here).map(|check| check.text().to_owned()).collect()
    };
    let layers = places.iter().zip(1..).map(|(place, depth)| Held {
        layer: format!("{}{}", place.layer, shown(place.level)),
        within: place.instance.to_string(),
        to: checks(depth),
    });
    let at = Path::from(&*path);
    let note = if spec.ignores().iter().any(|one| one.patterns().holds(&at)) {
        Some("no rule looks at it")
    } else {
        let tests = spec.tests().iter().any(|one| one.patterns().holds(&at));
        tests.then_some("it is test code, which most rules leave out")
    };
    Ok(Placed { layers: layers.collect(), everywhere: checks(0), note, path })
}

impl Display for Placed {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.path)?;
        self.note.map_or(Ok(()), |note| writeln!(f, "{note}"))?;
        if self.layers.is_empty() {
            writeln!(f, "no layer has it")?;
        }
        for Held { layer, within, to } in &self.layers {
            writeln!(f, "in {layer}, as {within}:")?;
            to.iter().try_for_each(|check| writeln!(f, "  {check}"))?;
        }
        writeln!(f, "everywhere:")?;
        self.everywhere.iter().try_for_each(|check| writeln!(f, "  {check}"))
    }
}
