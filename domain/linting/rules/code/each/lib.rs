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
use sdk::{Config, Filter, Kind, Place, Project, Selection, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let each = Each::read(config, place, project)?;
    let Selection { paths, findings: mut found } =
        Filter::from(each.select.path.clone()).select(&place.code);
    let paths = paths.iter().map(|path| project.file(path));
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
