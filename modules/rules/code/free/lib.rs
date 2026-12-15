//! `free`: a function that takes one thing of its own package, and nothing else, is that
//! thing's: a method of it, not a function beside it.
//!
//! ```kdl
//! free "struct|enum" path="*.rs"
//! ```
//!
//! Its argument is the kinds of types that can have methods. One that takes several things, a
//! list of them, or a type from elsewhere, belongs to none of them.

use kit::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    kit::homeless(
        config,
        project,
        |node| if let [param] = node.params.as_slice() { param.of.as_ref() } else { None },
        |node, of| {
            let message = format!("`{}` takes a `{}` and nothing else", node.name, of.name);
            let hint = format!("make it a method of `{}`, in {}", of.name, of.path);
            kit::finding(&node.path, node.line, message).hint(hint)
        },
    )
}

kit::rule!(check);
