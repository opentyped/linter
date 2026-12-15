//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```

use kit::{Config, Project, Result};

fn check(_: &Config, project: &Project) -> Result {
    let depth = project.layers.len();
    let lost = project.sources.iter().filter(|path| project.places(path).len() <= depth);
    let tell = |path: &String| {
        let found = kit::finding(path, None, "is in no layer");
        found.hint("move it into a layer, or name its layer in arch.spec")
    };
    Ok(lost.map(tell).collect())
}

kit::rule!(check);
