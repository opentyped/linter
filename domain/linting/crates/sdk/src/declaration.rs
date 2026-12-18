//! What a file declares.

mod id;
mod kind;
mod kinds;
mod lead;
mod param;
mod signature;
mod span;
mod symbol;

pub use id::Id;
pub use kinds::Kinds;
pub use lead::Lead;
pub use param::Param;
pub use signature::Signature;
pub use span::Span;
pub use symbol::Symbol;

pub use crate::contract::opentyped::linter::code::Kind;
use crate::{Line, Path, contract::opentyped::linter::code};

/// Something a file declares, the file itself among them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// Which it is.
    pub id: Id,
    /// The one it is declared in; none for a file.
    pub parent: Option<Id>,
    /// What it is, its name and its file; a file's name is without what it ends in.
    pub symbol: Symbol,
    /// The lines it is on.
    pub span: Span,
    /// Whether it can be named from outside.
    pub public: bool,
    /// What it says beside its name.
    pub signature: Signature,
}

impl From<code::Declaration> for Declaration {
    fn from(told: code::Declaration) -> Self {
        let signature = Signature {
            params: told.params.into_iter().map(Param::from).collect(),
            returns: told.returns,
            makes: told.makes.map(Symbol::from),
            owner: told.owner.map(Id::new),
            implements: told.implements,
            named: told.named.map(Lead::from),
            implemented: told.implemented.into_iter().map(Lead::from).collect(),
            attributes: told.attributes,
        };
        Self {
            id: Id::new(told.id),
            parent: told.parent.map(Id::new),
            symbol: Symbol { kind: told.kind, name: told.name, path: Path::from(told.path) },
            span: Span { first: Line::from(told.line), lines: told.lines },
            public: told.public,
            signature,
        }
    }
}
