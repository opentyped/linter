//! A declaration of the project, placed among all.

pub(crate) mod signature;

use lang::DeclarationId;

pub use signature::{ParamType, Types};

/// A declaration of the project: what its file says of it, numbered among all.
#[derive(Clone, Debug)]
pub struct Declaration {
    /// Its number across the project: files in path order, then as written.
    pub id: DeclarationId,
    /// The file it is in, an index into the graph's files.
    pub file: u32,
    /// Whether it is test code: as its file says, or because its file or module is.
    pub test: bool,
    /// What its file says of it: its kind, name, lines and signature.
    pub syntax: lang::Declaration,
    /// What the types its signature writes were found to be.
    pub types: Types,
}

impl Declaration {
    /// The one `syntax` says, numbered `id` across the project, in the file `file`; all of it test
    /// code where `test` says so. Nothing is known of its types yet.
    #[must_use]
    pub fn new(syntax: lang::Declaration, id: DeclarationId, file: u32, test: bool) -> Self {
        let params = vec![ParamType::Unknown; syntax.signature.params.len()];
        let test = test || syntax.is_test();
        let types = Types { params, ..Types::default() };
        Self { id, file, test, syntax, types }
    }
}
