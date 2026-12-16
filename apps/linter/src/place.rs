//! Where a file belongs, and what it is held to there: asked before it is written.

use anyhow::Result;
use arch::Arch;
use serde_json::{Value, json};
use spec::{Check, place};

use crate::overview::shown;

/// The layers of what is at `path`, or would be, and the checks of each, as the spec has them.
pub(crate) fn answer(arch: &Arch, path: &str) -> Result<Value> {
    let (spec, path) = (arch.kept.spec()?, &arch.folder.path(path)?);
    let places = place(&spec.layers, arch.equipment(&arch.kept.last()?)?.located(path)?);
    let names: Vec<&String> = places.iter().map(|place| &place.layer).collect();
    let checks = |depth: usize| -> Vec<&str> {
        let here = |check: &&Check| check.layers.iter().eq(names[..depth].iter().copied());
        spec.checks.iter().filter(here).map(|check| check.text.as_str()).collect()
    };
    let layers = places.iter().zip(1..).map(|(place, depth)| {
        let layer = format!("{}{}", place.layer, shown(place.level));
        json!({ "layer": layer, "in": place.instance, "held to": checks(depth) })
    });
    let mut answer = json!({
        "path": path,
        "layers": layers.collect::<Vec<_>>(),
        "everywhere": checks(0),
    });
    let one_of = |paths: &[spec::Paths]| paths.iter().any(|one| one.has(path));
    for (note, is) in [
        ("no rule looks at it", one_of(&spec.ignore)),
        ("it is test code, which most rules leave out", one_of(&spec.tests)),
    ] {
        if is {
            answer["note"] = json!(note);
            break;
        }
    }
    Ok(answer)
}
