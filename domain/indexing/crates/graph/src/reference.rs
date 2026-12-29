//! A place that names something, and where that leads.

mod name;
mod origin;
mod target;

use lang::DeclarationId;
use position::{Line, Span};

pub use name::Name;
pub use origin::{Origin, Outside};
pub use target::Target;

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost declaration it is in.
    pub from: DeclarationId,
    /// Its line.
    pub line: Line,
    /// The source name, absent on file includes and manifest dependencies.
    pub span: Option<Span>,
    /// What is named, an imported alias replaced by its import.
    pub name: Name,
    /// Whether this occurrence is the callee of a direct call.
    pub called: bool,
    /// Where that leads.
    pub target: Target,
    /// Whether it is test code.
    pub test: bool,
    /// Whether an import says it.
    pub imported: bool,
}
