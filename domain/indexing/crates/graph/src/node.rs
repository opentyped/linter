//! A declaration of the project, placed among all, and what linking found of its types.

use lang::Declaration;

/// A declaration of the project.
#[derive(Clone, Debug)]
pub struct Node {
    /// Its number across the project: files in path order, then as written.
    pub id: u32,
    /// The file it is in, an index into the graph's files.
    pub file: u32,
    /// Whether it is test code: as its file says, or because its file or module is.
    pub test: bool,
    /// What its file says of it.
    pub declaration: Declaration,
    /// What the types its signature writes were found to be.
    pub types: Types,
}

impl Node {
    /// The node of `declaration`, whose id is its number across the project, in the file `file`;
    /// all of it test code where `test` says so. Nothing is known of its types yet.
    #[must_use]
    pub fn new(declaration: Declaration, file: u32, test: bool) -> Self {
        let params = vec![ParamType::Unknown; declaration.signature.params.len()];
        let test = test || declaration.test;
        Self {
            id: declaration.id,
            file,
            test,
            declaration,
            types: Types { params, ..Types::default() },
        }
    }
}

/// What the types a declaration's signature writes were found to be, among the project's.
#[derive(Clone, Debug, Default)]
pub struct Types {
    /// The type of the project it returns, or its field is of.
    pub makes: Option<u32>,
    /// The type of the project it is a member of, wherever it is written.
    pub owner: Option<u32>,
    /// What the type of each of its parameters is.
    pub params: Vec<ParamType>,
}

/// What the type a parameter is written with was found to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParamType {
    /// Not known: not written, or naming what was not found.
    #[default]
    Unknown,
    /// This declaration of the project: of `&Wallet`, not of `Vec<Wallet>`.
    Of(u32),
    /// Nothing of the project: all it names is from outside.
    Outside,
}
