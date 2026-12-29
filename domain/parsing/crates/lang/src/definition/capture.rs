//! What a capture of a language's query says, by its word.

use std::str::FromStr;

use anyhow::bail;

use crate::unit::{
    declaration::{Kind, Visibility},
    locals::{Receiver, Space},
    piece::Shape,
    reference::Role,
};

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
    Visibility(Visibility),
    StaticMethod,
    Variadic,
    StaticImport,
    Attribute,
    /// The declaration something is said of, when it is neither around it nor after it.
    Of,
    /// The type a method is written for, when it is written outside it.
    Owner,
    /// The type a trait is implemented for, including its arguments.
    ImplOwner,
    /// How a method takes its receiver.
    ReceiverForm(Receiver),
    /// A name the declaration gives to a value or type of its own: it hides what is declared
    /// outside.
    Local(Space),
    /// Syntax whose [`Self::Local`]s are known only after [`Self::LocalsSince`], to the end of
    /// [`Self::LocalsUntil`]: `view` in `let view = view();`, where the second is the function.
    Locals,
    LocalsSince,
    LocalsUntil,
    /// Code with a receiver, whose members it names as its own before all that is around it: a
    /// lambda or a function with a receiver. What a name is there, its syntax does not say.
    Receiver,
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
    /// The local name of a file export, optionally renamed by `@alias` or `@nameless`.
    Export,
    /// A binding in file scope that an export list can name.
    ExportBinding,
    /// The export exposes only the type, leaving a value of the same name local.
    TypeExport,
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
    /// An import restricted to its declaring module unless explicitly passed on.
    LocalImport,
    /// The module in whose subtree the import is visible.
    ImportScope,
    /// A name used, and what it is looked for as.
    Reference(Role),
    /// Tokens with no syntax of their own, a macro's arguments: paths in them are read.
    Tokens,
    /// Only there for the query's own predicates: `@_x`.
    Own,
}

impl Capture {
    /// Whether it says something of a declaration.
    pub(crate) const fn says(self) -> bool {
        use Capture::{
            Attribute, Derives, Implements, Owner, Param, Returns, StaticMethod, Test, Variadic,
            Visibility,
        };
        matches!(
            self,
            Attribute
                | Derives
                | Implements
                | Owner
                | Param
                | Visibility(_)
                | Returns
                | StaticMethod
                | Variadic
                | Test
        )
    }

    /// Whether it says what syntax is, or something of it, which a later `@not` takes back.
    pub(crate) const fn claims(self) -> bool {
        matches!(self, Self::Kind(_) | Self::Shape(_)) || self.says()
    }

    /// Whether it annotates the declaration it stands before: an attribute, a derive, a test
    /// annotation.
    pub(crate) const fn annotates(self) -> bool {
        matches!(self, Self::Attribute | Self::Derives | Self::Test)
    }
}

/// The words of the captures that are neither a kind nor a shape, each with what it says.
const WORDS: &[(&str, Capture)] = &[
    ("name", Capture::Name),
    ("alias", Capture::Alias),
    ("public", Capture::Visibility(Visibility::Public)),
    ("restricted", Capture::Visibility(Visibility::Restricted)),
    ("package", Capture::Visibility(Visibility::Package)),
    ("private", Capture::Visibility(Visibility::Private)),
    ("of", Capture::Of),
    ("owner", Capture::Owner),
    ("impl.owner", Capture::ImplOwner),
    ("receiver.value", Capture::ReceiverForm(Receiver::Value)),
    ("receiver.shared", Capture::ReceiverForm(Receiver::Shared)),
    ("receiver.mutable", Capture::ReceiverForm(Receiver::Mutable)),
    ("attribute", Capture::Attribute),
    ("returns", Capture::Returns),
    ("returns.of", Capture::ReturnsOf),
    ("implements", Capture::Implements),
    ("derives", Capture::Derives),
    ("param", Capture::Param),
    ("param.of", Capture::ParamOf),
    ("type", Capture::Type),
    ("test", Capture::Test),
    ("rest", Capture::Rest),
    ("not", Capture::Not),
    ("broken", Capture::Broken),
    ("local", Capture::Local(Space::Value)),
    ("local.type", Capture::Local(Space::Type)),
    ("locals", Capture::Locals),
    ("locals.since", Capture::LocalsSince),
    ("locals.until", Capture::LocalsUntil),
    ("given", Capture::Receiver),
    ("namespace", Capture::Namespace),
    ("arguments", Capture::Arguments),
    ("reference", Capture::Reference(Role::Value)),
    ("reference.member", Capture::Reference(Role::Member)),
    ("reference.method", Capture::Reference(Role::Method)),
    ("reference.selector", Capture::Reference(Role::Selector)),
    ("method.static", Capture::StaticMethod),
    ("method.variadic", Capture::Variadic),
    ("import.static", Capture::StaticImport),
    ("reference.near", Capture::Reference(Role::MemberOrValue)),
    ("reference.type", Capture::Reference(Role::Type)),
    ("tokens", Capture::Tokens),
    ("import", Capture::Import),
    ("open", Capture::Open),
    ("shared", Capture::Shared),
    ("but", Capture::But),
    ("passed", Capture::Passed),
    ("import.local", Capture::LocalImport),
    ("import.scope", Capture::ImportScope),
    ("export", Capture::Export),
    ("export.binding", Capture::ExportBinding),
    ("export.type", Capture::TypeExport),
    ("nameless", Capture::Nameless),
    ("import.file", Capture::Include),
    ("test.module", Capture::TestModule),
];

impl FromStr for Capture {
    type Err = anyhow::Error;

    /// What the capture `word` says: a word above, a kind, a shape, or one of the query's own.
    fn from_str(word: &str) -> anyhow::Result<Self> {
        if let Some((_, capture)) = WORDS.iter().find(|(known, _)| *known == word) {
            return Ok(*capture);
        }
        Ok(match (word.parse(), word.parse()) {
            _ if word.starts_with('_') => Self::Own,
            (Ok(kind), _) => Self::Kind(kind),
            (_, Ok(shape)) => Self::Shape(shape),
            _ => bail!("`@{word}` is no kind, no shape and nothing said of a node"),
        })
    }
}
