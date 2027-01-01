//! Something a file declares, and what is said of it.

use position::{Line, Lines, Span};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, IntoStaticStr, VariantArray};

use super::Renumber;

/// Something a file declares; the file is one too.
#[derive(Clone, Debug)]
pub struct Declaration {
    /// The one it is declared in; none for a file.
    pub parent: Option<DeclarationId>,
    /// What it is.
    pub kind: Kind,
    /// Its name; a file's is without its extension.
    pub name: String,
    /// The lines it is on.
    pub lines: Lines,
    /// Where it is written, including the exact name when present.
    pub source: Source,
    /// Who can use this declaration.
    pub visibility: Visibility,
    /// How much of it is test code.
    pub test: Test,
    /// How it is declared, beside its name.
    pub signature: Signature,
    /// Its attributes, decorators or annotations.
    pub attributes: Vec<String>,
}

/// A subclass or package can call a restricted method without a public export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Visibility {
    /// Local to its declaring scope.
    Private,
    /// Inherited only within the declaring package.
    Package,
    /// Available to a wider scope such as a package, module or subclass.
    Restricted,
    /// Exposed to consumers.
    Public,
}

/// Byte ranges belong to the same file revision as the syntax tree.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    /// Start of the declaration including its preceding comments and attributes.
    pub lead: Line,
    /// The complete declaration, or the whole file for a file declaration.
    pub span: Span,
    /// The name as written. Synthesized names have no token.
    pub name: Option<Span>,
}

impl Declaration {
    /// Only adjacent siblings with the same kind, name and arity can share a declaration.
    pub(crate) fn matches_clause(&self, later: &Self) -> bool {
        let supports_clauses = matches!(later.kind, Kind::Function | Kind::Method | Kind::Macro);
        let same_arity = self.signature.params.len() == later.signature.params.len();
        supports_clauses && same_arity && self.kind == later.kind && self.name == later.name
    }

    /// Append attributes and extend the range while retaining the first signature.
    pub(crate) fn join_clause(&mut self, mut later: Self) {
        self.lines.last = later.lines.last;
        self.attributes.append(&mut later.attributes);
        self.source.span.end = later.source.span.end;
    }

    /// Whether an external consumer can name it.
    #[must_use]
    pub const fn is_public(&self) -> bool {
        matches!(self.visibility, Visibility::Public)
    }

    /// Whether a local review can rule out callers in other scopes.
    #[must_use]
    pub const fn is_private(&self) -> bool {
        matches!(self.visibility, Visibility::Private)
    }

    /// A `kind` called `name` on `lines`, of which nothing else is known: a manifest is one.
    #[must_use]
    pub fn bare(kind: Kind, name: &str, lines: Lines) -> Self {
        Self {
            parent: None,
            kind,
            name: name.to_owned(),
            lines,
            source: Source { lead: lines.first, span: Span::ALL, name: None },
            visibility: Visibility::Private,
            test: Test::default(),
            signature: Signature::default(),
            attributes: Vec::new(),
        }
    }

    /// Whether all of it is test code.
    #[must_use]
    pub const fn is_test(&self) -> bool {
        matches!(self.test, Test::All)
    }

    /// How many lines it has, but those of test code in it.
    #[must_use]
    pub fn size(&self) -> u32 {
        match self.test {
            Test::All => self.lines.count(),
            Test::Part(test) => self.lines.count().saturating_sub(test),
        }
    }
}

impl Renumber for Declaration {
    fn after(self, first: u32) -> Self {
        Self { parent: self.parent.after(first), ..self }
    }
}

/// A declaration, by its place among those of its file, the file first: the file is 0. Moved
/// after the declarations of other files, it is its place among all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeclarationId(u32);

impl DeclarationId {
    /// The file itself.
    pub const FILE: Self = Self(0);

    /// Its place in a list of declarations.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<u32> for DeclarationId {
    fn from(number: u32) -> Self {
        Self(number)
    }
}

impl From<DeclarationId> for u32 {
    fn from(id: DeclarationId) -> Self {
        id.0
    }
}

impl Renumber for DeclarationId {
    fn after(self, first: u32) -> Self {
        Self(self.0 + first)
    }
}

/// What something declared is.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Display,
    EnumString,
    IntoStaticStr,
    VariantArray,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
#[expect(missing_docs, reason = "each is its own name")]
pub enum Kind {
    #[default]
    File,
    Module,
    Class,
    Struct,
    Union,
    Interface,
    Trait,
    Impl,
    Enum,
    EnumMember,
    TypeAlias,
    Function,
    Method,
    Field,
    Constant,
    Variable,
    Macro,
}

impl Kind {
    /// Whether it is a type that can have members.
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Struct | Self::Union | Self::Interface | Self::Trait | Self::Enum
        )
    }

    /// Whether it can be called: who writes its name in a call may call it.
    #[must_use]
    pub const fn is_callable(self) -> bool {
        matches!(self, Self::Function | Self::Method)
    }

    /// Whether it is a part of what holds it: a field of a type, a member of an enum.
    #[must_use]
    pub const fn is_member(self) -> bool {
        matches!(self, Self::Field | Self::EnumMember)
    }
}

/// How much of a declaration is test code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    /// All of it: it is annotated as test code, or is in what is.
    All,
    /// Part of it: this many of its lines, those of what is annotated as test code in it.
    Part(u32),
}

impl Default for Test {
    fn default() -> Self {
        Self::Part(0)
    }
}

/// What a declaration says beside its name, as written.
#[derive(Clone, Debug, Default)]
pub struct Signature {
    /// Whether this method can be called without a receiver.
    pub is_static: bool,
    /// Whether the final parameter accepts a variable number of arguments.
    pub variadic: bool,
    /// What it takes, the receiver left out.
    pub params: Vec<Param>,
    /// What it returns, or the type of a field.
    pub returns: Option<String>,
    /// The one type that is, by its name: of `Wallet` or `Option<Wallet>`, `Wallet`.
    pub makes: Option<String>,
    /// The type it is a member of, wherever it is written.
    pub owner: Option<String>,
    /// What it is by declaring it: the trait of an `impl`, a class it extends.
    pub implements: Vec<String>,
}

/// One name a function takes.
#[derive(Clone, Debug)]
pub struct Param {
    /// Its name or pattern.
    pub name: String,
    /// Its type, as written.
    pub written: Option<WrittenType>,
    /// The one type that is, by its name: of `&Wallet`, `Wallet`; of `Vec<Wallet>`, none.
    pub of: Option<String>,
}

/// A type as written, and where.
#[derive(Clone, Debug)]
pub struct WrittenType {
    /// Its text, on one line.
    pub text: String,
    /// Its bytes; none where it has text in it, for then it may be a type in words: `"Wallet"`.
    pub span: Option<Span>,
}
