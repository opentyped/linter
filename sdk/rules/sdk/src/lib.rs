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
//! An error of it is a mistake in `config`: said once, not per file. What its file starts with, in
//! `//!`, is what `linter describe` says of it: its name, what it is for, and a block of
//! `kdl` with how a spec says it.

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
#[doc(hidden)]
pub use config::about;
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
            fn about() -> String {
                // linter:allow once -- it is what who builds it is told it by
                $crate::about(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs")))
            }

            fn check(request: $crate::Request) -> $crate::Result {
                $crate::run($check, request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
