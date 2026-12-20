use super::Target;
use crate::{Symbol, contract::code};

/// What a name a declaration says of itself resolves to: the type an `impl` is for, a trait it implements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// Where it leads.
    pub target: Target,
    /// What it names, when the project declares that: past what `target` passes on.
    pub declared: Option<Symbol>,
}

impl From<code::Resolution> for Resolution {
    fn from(resolution: code::Resolution) -> Self {
        let code::Resolution { target, declared } = resolution;
        Self { target: target.into(), declared: declared.map(Symbol::from) }
    }
}
