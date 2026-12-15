use serde::Serialize;

use crate::{Kind, Shape};

/// Something declared.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Node {
    /// Its index in what holds it.
    pub id: u32,
    /// What it is declared in; `None` for a file.
    pub parent: Option<u32>,
    /// The file it is in, an index into the project's files.
    #[serde(skip)]
    pub file: u32,
    /// What it is.
    pub kind: Kind,
    /// Its name; a file's is without its extension.
    pub name: String,
    /// The lines it is on.
    pub span: Span,
    /// Whether it can be named from outside.
    pub public: bool,
    /// Whether it is test code.
    pub test: bool,
    /// How it is declared.
    pub signature: Signature,
}

/// The lines of a file something is on, from 1.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Span {
    /// The first.
    pub first: u32,
    /// The last.
    pub last: u32,
    /// How many of them are test code inside something that is not.
    pub test: u32,
}

/// What a declaration says beside its name, as written.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Signature {
    /// What it takes, the receiver excluded.
    pub params: Vec<Param>,
    /// What it returns, or the type of a field.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The node of that, when it is one type of the project, or one or nothing, or an error.
    pub makes: Option<u32>,
    /// The type it is a member of, wherever it is written.
    pub of: Option<String>,
    /// The node of that type, when it is one of the project.
    pub owner: Option<u32>,
    /// What it is by declaring it, as written: the trait of an `impl`, a class it extends.
    pub implements: Vec<String>,
    /// Its attributes, decorators or annotations.
    pub attributes: Vec<String>,
}

/// One piece of code inside a declaration.
#[derive(Clone, Debug)]
pub struct Syntax {
    /// What it is.
    pub shape: Shape,
    /// The piece around it, an index into its file's.
    pub parent: Option<u32>,
    /// The node it is in.
    pub node: u32,
    /// The lines it is on.
    pub span: Span,
    /// Whether an attribute says it: it is of a declaration, and not in its code.
    pub attribute: bool,
    /// What is called, or a literal or comment, as written.
    pub text: String,
}

/// A parameter.
#[derive(Clone, Debug, Serialize)]
pub struct Param {
    /// Its name or pattern.
    pub name: String,
    /// Its type, as written.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The node its type is, when it is one of the project: of `&Wallet`, not of
    /// `Vec<Wallet>`.
    pub of: Option<u32>,
    /// Whether its type is written, and nothing in it is of the project.
    pub outside: bool,
}

impl Node {
    /// A `kind` called `name`, of which nothing else is known yet.
    #[must_use]
    pub fn new(kind: Kind, name: &str, span: Span) -> Self {
        Self { kind, name: name.to_owned(), span, ..Self::default() }
    }
}

impl Span {
    /// How many lines it has, test code excluded.
    #[must_use]
    pub fn lines(self) -> u32 {
        (self.last + 1).saturating_sub(self.first + self.test)
    }
}

/// A comment that says some rules do not count in one place.
#[derive(Clone, Debug)]
pub struct Allow {
    /// The line it is on.
    pub line: u32,
    /// The rules, by the names the spec gives them.
    pub rules: Vec<String>,
    /// Why; empty when it does not say.
    pub reason: String,
    /// The lines it is about; `None` is the whole file.
    pub lines: Option<(u32, u32)>,
}

impl Allow {
    /// Whether it is about `line`; what is about no line is about the file.
    #[must_use]
    pub fn covers(&self, line: Option<u32>) -> bool {
        let Some((first, last)) = self.lines else { return true };
        line.is_some_and(|line| (first..=last).contains(&line))
    }
}
