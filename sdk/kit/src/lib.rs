//! What a rule is written with. A rule is a type, one function and one line:
//!
//! ```ignore
//! struct Deny;
//!
//! impl kit::Rule for Deny {
//!     fn check(config: &kit::Config, project: &kit::Project) -> kit::Result {
//!         …
//!     }
//! }
//!
//! kit::rule!(Deny);
//! ```

#[doc(hidden)]
pub mod bindings;
mod kind;
mod project;
mod rule;

pub use bindings::{
    Finding,
    opentyped::linter::{
        process::Output,
        project::{Kind, Node, Package, Param, Place, Reference, Shape, Syntax, Target},
    },
};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use contract::Config;
pub use project::Project;
#[doc(hidden)]
pub use rule::run;
pub use rule::{Result, Rule, failed, finding, idle, unformatted};

/// Makes a [`Rule`] the rule of its module.
#[macro_export]
macro_rules! rule {
    ($rule:ty) => {
        struct Module;

        impl $crate::Guest for Module {
            fn check(request: $crate::Request) -> $crate::Result {
                $crate::run::<$rule>(request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
