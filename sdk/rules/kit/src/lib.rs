//! What a rule is written with. A rule is a function and one line:
//!
//! ```ignore
//! fn check(config: &kit::Config, project: &kit::Project) -> kit::Result {
//!     …
//! }
//!
//! kit::rule!(check);
//! ```
//!
//! An error of it is a mistake in `config`: said once, not per file.

#[doc(hidden)]
pub mod bindings;
mod kind;
mod meaning;
mod project;
mod rule;

pub use bindings::{
    Finding,
    opentyped::linter::{
        process::Output,
        project::{
            Declared, Kind, Node, Origin, Package, Param, Place, Reference, Shape, Spelled, Syntax,
            Target,
        },
    },
    opentyped::packages::manifests::{Dependency, Offer, Purpose, Source, Version},
};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use config::Config;
pub use project::Project;
#[doc(hidden)]
pub use rule::run;
pub use rule::{
    Allowed, Result, below, failed, finding, homeless, inside, nowhere, stray, unformatted,
};

/// Makes a function the rule of its module.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        impl $crate::Guest for Module {
            fn check(request: $crate::Request) -> $crate::Result {
                $crate::run($check, request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
