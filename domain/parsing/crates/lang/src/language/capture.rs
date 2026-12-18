//! What a capture of a language's query says, by its word.

use std::str::FromStr;

use anyhow::bail;

use crate::{Kind, Shape, Sought, Space};

// linter:allow twins -- what a query can say of code is what a spec can ask of it
/// What a capture of the query says of the syntax it captures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Capture {
    /// It declares something of this kind.
    Kind(Kind),
    /// It is a piece of code of this shape.
    Shape(Shape),
    /// What an earlier pattern said this syntax is, it is not.
    Not,
    Name,
    Alias,
    Public,
    Private,
    Attribute,
    /// The declaration something is said of, when it is neither around it nor after it.
    Of,
    /// The type a method is written for, when it is written outside it.
    Owner,
    /// A name the declaration gives to a value or type of its own: it hides what is declared
    /// outside.
    Local(Space),
    /// Syntax whose [`Self::Local`]s are known only after [`Self::Since`], to the end of
    /// [`Self::Until`]: `view` in `let view = view();`, where the second is the function.
    Locals,
    Since,
    Until,
    /// Code that is given something whose members it names as its own, before all that is around
    /// it: a lambda or a function with a receiver. What a name is there, its syntax does not say.
    Given,
    /// What the grammar takes for something it is not, and says nothing of. Where another pattern
    /// has a `@_name` for it, that knows what it is.
    Broken,
    /// The namespace or package the file is in.
    Namespace,
    /// Where a call's arguments start: what it calls is before.
    Arguments,
    /// What comes right after something, and is of it: the body of a method, what is called of
    /// `a` in `a.b()`.
    Rest,
    Returns,
    /// The name in what it returns, when that is one type, or one or nothing, or an error.
    ReturnsOf,
    /// What a type is by declaring it: a trait, a class it extends.
    Implements,
    /// The same, said by an attribute.
    Derives,
    Param,
    /// The name in a parameter's type, when that is one type and not something of it: of
    /// `&Wallet`, not of `Vec<Wallet>`.
    ParamOf,
    Type,
    Test,
    Import,
    /// A file, by its path from the one that names it.
    Include,
    /// A module in a file of its own: test code when what stands before it says so.
    TestModule,
    /// What a file calls itself what it exports as `@alias`, or without a name.
    Export,
    /// Beside an import or export: it is of the one thing a file exports without a name.
    Nameless,
    /// Beside an import: it is of everything in there.
    Open,
    /// What says that an import is of every file of the package.
    Shared,
    /// Beside that: but for this.
    But,
    /// Beside an import: who imports the file has it too.
    Passed,
    /// A name used, and what it is looked for as.
    Reference(Sought),
    /// Tokens with no syntax of their own, a macro's arguments: paths in them are read.
    Tokens,
    /// Only there for the query's own predicates: `@_x`.
    Own,
}

impl Capture {
    /// Whether it says something of a declaration.
    pub(crate) const fn says(self) -> bool {
        use Capture::{
            Attribute, Derives, Implements, Owner, Param, Private, Public, Returns, Test,
        };
        matches!(
            self,
            Attribute | Derives | Implements | Owner | Param | Private | Public | Returns | Test
        )
    }

    /// Whether it marks the declaration it stands before: an attribute, a derive, a test mark.
    pub(crate) const fn marks(self) -> bool {
        matches!(self, Self::Attribute | Self::Derives | Self::Test)
    }

    /// The one its word names, of those said of a declaration or a name.
    fn said(word: &str) -> Option<Self> {
        Some(match word {
            "name" => Self::Name,
            "alias" => Self::Alias,
            "public" => Self::Public,
            "private" => Self::Private,
            "of" => Self::Of,
            "owner" => Self::Owner,
            "attribute" => Self::Attribute,
            "returns" => Self::Returns,
            "returns.of" => Self::ReturnsOf,
            "implements" => Self::Implements,
            "derives" => Self::Derives,
            "param" => Self::Param,
            "param.of" => Self::ParamOf,
            "type" => Self::Type,
            "test" => Self::Test,
            "rest" => Self::Rest,
            "not" => Self::Not,
            "broken" => Self::Broken,
            _ => return Self::named(word),
        })
    }

    /// The one its word names, of those said of names and imports.
    fn named(word: &str) -> Option<Self> {
        Some(match word {
            "local" => Self::Local(Space::Value),
            "local.type" => Self::Local(Space::Type),
            "locals" => Self::Locals,
            "locals.since" => Self::Since,
            "locals.until" => Self::Until,
            "given" => Self::Given,
            "namespace" => Self::Namespace,
            "arguments" => Self::Arguments,
            "reference" => Self::Reference(Sought::Value),
            "reference.member" => Self::Reference(Sought::Member),
            "reference.near" => Self::Reference(Sought::Near),
            "reference.type" => Self::Reference(Sought::Type),
            "tokens" => Self::Tokens,
            _ => return Self::imported(word),
        })
    }

    /// The one its word names, of those said of imports and exports.
    fn imported(word: &str) -> Option<Self> {
        Some(match word {
            "import" => Self::Import,
            "open" => Self::Open,
            "shared" => Self::Shared,
            "but" => Self::But,
            "passed" => Self::Passed,
            "export" => Self::Export,
            "nameless" => Self::Nameless,
            "import.file" => Self::Include,
            "test.module" => Self::TestModule,
            _ => return None,
        })
    }
}

impl FromStr for Capture {
    type Err = anyhow::Error;

    /// What the capture `word` says: a word above, a kind, a shape, or one of the query's own.
    fn from_str(word: &str) -> anyhow::Result<Self> {
        if let Some(said) = Self::said(word) {
            return Ok(said);
        }
        Ok(match (word.parse(), word.parse()) {
            _ if word.starts_with('_') => Self::Own,
            (Ok(kind), _) => Self::Kind(kind),
            (_, Ok(shape)) => Self::Shape(shape),
            _ => bail!("`@{word}` is no kind, no shape and nothing said of a node"),
        })
    }
}
