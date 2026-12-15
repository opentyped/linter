//! `each`: every declaration of a kind looks a certain way.
//!
//! ```kdl
//! each "trait" { has "method" max=10 }
//! each "function" public=#true {
//!     name "get_*|find_*"
//!     param 1 name="conn" type="&mut Conn"
//! }
//! ```

mod each;
mod expect;
mod pattern;
mod select;

use each::Each;
use kit::{Config, Kind, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let each = Each::read(config, project)?;
    let (paths, mut found) = kit::inside(&project.sources, each.select.path.as_deref());
    for path in paths {
        for kind in Kind::ALL.iter().filter(|kind| each.counts(**kind)) {
            project.tells(path, *kind)?;
        }
        let nodes = project.nodes(path);
        for node in &nodes {
            each.look(project, &nodes[0].name, node, &mut found);
        }
    }
    Ok(found)
}

kit::rule!(check);
