//! A place that names something, and where that leads.

mod name;
mod origin;
mod target;

use lang::DeclarationId;

pub use name::Name;
pub(crate) use name::is_letter;
pub use origin::{Origin, Outside};
pub use target::Target;

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost declaration it is in.
    pub from: DeclarationId,
    /// Its line, from 1.
    pub line: u32,
    /// What is named, an imported alias replaced by its import.
    pub name: Name,
    /// Where that leads.
    pub target: Target,
    /// Whether it is test code.
    pub test: bool,
    /// Whether an import says it.
    pub imported: bool,
}
