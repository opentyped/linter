//! `factory`: a function that makes one thing of its own package, out of nothing else of the
//! project, is how that thing is made: a constructor in it, not a function beside it.
//!
//! ```kdl
//! factory "struct|enum" path="*.rs"
//! ```
//!
//! Its argument is the kinds of types that can have constructors. `T`, one or nothing, and one or
//! an error are all one `T`. What takes something of the project turns one thing into another, and
//! which of the two it belongs to is not for a rule to say. Nor is it when a type is not written.

use kit::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    kit::homeless(
        config,
        project,
        // It is known to take nothing of the project.
        |node| node.makes.as_ref().filter(|_| node.params.iter().all(|param| param.outside)),
        |node, of| {
            let message = format!("`{}` makes a `{}` out of nothing else here", node.name, of.name);
            let hint = format!("make it a constructor of `{}`, in {}", of.name, of.path);
            kit::finding(&node.path, node.line, message).hint(hint)
        },
    )
}

kit::rule!(check);
