use super::Symbol;
use crate::{contract::opentyped::linter::code, reference::Target};

/// Where a name a declaration says of itself leads: the type an `impl` is for, a trait it implements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lead {
    /// Where it leads.
    pub target: Target,
    /// What it names, when the project declares that: past what `target` passes on.
    pub declared: Option<Symbol>,
}

impl From<code::Lead> for Lead {
    fn from(lead: code::Lead) -> Self {
        let code::Lead { target, declared } = lead;
        Self { target: target.into(), declared: declared.map(Symbol::from) }
    }
}
