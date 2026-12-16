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
pub mod code;
mod kind;
mod meaning;
mod packages;
pub mod programs;
mod project;
mod rule;

pub use bindings::{
    Finding,
    opentyped::linter::{
        code::{Declared, Kind, Node, Origin, Param, Reference, Shape, Spelled, Syntax, Target},
        files::{Level, Place},
        packages::Package,
        process::Output,
    },
    opentyped::packages::manifests::{Dependency, Offer, Purpose, Source, Version},
};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use config::Config;
#[doc(hidden)]
pub use config::about;
pub use packages::Packages;
pub use project::Project;
#[doc(hidden)]
pub use rule::run;
pub use rule::{
    Allowed, Result, below, failed, finding, homeless, inside, nowhere, stray, unformatted, unsaid,
};

/// Makes a function the rule of its module. It is said in `lib.rs`.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        impl $crate::Guest for Module {
            fn about() -> String {
                $crate::about(include_str!("lib.rs"))
            }

            fn check(request: $crate::Request) -> $crate::Result {
                $crate::run($check, request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
