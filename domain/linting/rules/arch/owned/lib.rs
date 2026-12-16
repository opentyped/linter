//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```

use sdk::{Config, File, Project, Result};

fn check(_: &Config, project: &Project) -> Result {
    let depth = project.layer.names.len();
    let lost = project.code().filter(|file| file.places().len() <= depth);
    let tell = |file: File| {
        let found = file.finding(None, "is in no layer");
        found.hint("move it into a layer, or name its layer in arch.spec")
    };
    Ok(lost.map(tell).collect())
}

sdk::rule!(check);
