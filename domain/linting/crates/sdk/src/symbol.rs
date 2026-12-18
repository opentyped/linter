use crate::{
    Path,
    bindings::opentyped::linter::code::{Declared, Kind},
};

/// A declaration of the project by what it is, its name and its file: the struct `Wallet` in `src/wallet.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// What it is.
    pub kind: Kind,
    /// Its name.
    pub name: String,
    /// The file that declares it.
    pub path: Path,
}

impl From<Declared> for Symbol {
    fn from(declared: Declared) -> Self {
        let Declared { kind, name, path } = declared;
        Self { kind, name, path: Path::from(path) }
    }
}
