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
use kit::{Config, Project, Result, Rule};

impl Rule for Each {
    fn check(config: &Config, project: &Project) -> Result {
        let (each, mut found) = (Self::read(config)?, Vec::new());
        for path in &project.sources {
            let nodes = project.nodes(path);
            for node in &nodes {
                each.check(node, &nodes, &mut found);
            }
        }
        Ok(found)
    }
}

kit::rule!(Each);
