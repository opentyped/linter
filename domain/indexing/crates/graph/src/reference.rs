//! A place that names something, and where that leads.

mod name;
mod outside;
mod target;

use lang::DeclarationId;
use position::Line;

pub use name::Name;
pub use outside::{Origin, Outside};
pub use target::Target;

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost declaration it is in.
    pub from: DeclarationId,
    /// Its line.
    pub line: Line,
    /// What is named, an imported alias replaced by its import.
    pub name: Name,
    /// Where that leads.
    pub target: Target,
    /// Whether it is test code.
    pub test: bool,
    /// Whether an import says it.
    pub imported: bool,
}
