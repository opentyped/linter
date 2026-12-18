//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```

use sdk::{Config, File, Finding, Place, Project, Verdict};

fn check(_: &Config, place: &Place, project: &Project) -> Verdict {
    let depth = place.layer.depth();
    let lost = place.code.iter().map(|path| project.file(path));
    let lost = lost.filter(|file| file.places().len() <= depth);
    let tell = |file: File| {
        let found = Finding::at(file.path, None, "is in no layer");
        found.hint("move it into a layer, or name its layer in arch.spec")
    };
    Ok(lost.map(tell).collect())
}

sdk::rule!(check);
