//! `each`: every declaration of a kind looks a certain way.
//!
//! ```kdl
//! each "trait" { has "method" max=10 }
//! each "function" public=#true {
//!     name "get_*|find_*"
//!     param 1 name="conn" type="&mut Conn"
//! }
//! each "method" public=#true { avoids "u32" "(*" }
//! ```

mod each;
mod expect;
mod pattern;
mod select;

use each::Each;
use sdk::{Config, Kind, Project, Verdict};

fn check(config: &Config, project: &Project) -> Verdict {
    let each = Each::read(config, project)?;
    let (paths, mut found) = project.matching(project.code(), each.select.path.as_deref());
    for file in paths {
        for kind in Kind::ALL.iter().filter(|kind| each.counts(**kind)) {
            file.tells(*kind)?;
        }
        let nodes = file.declarations();
        for node in &nodes {
            each.look(&nodes[0].name, node, &mut found);
        }
    }
    Ok(found)
}

sdk::rule!(check);
