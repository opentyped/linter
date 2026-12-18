//! Where a name is written, as far as looking it up goes.

use crate::Node;
use lang::{Here, Import, Kind, Language, Path, Sought, Space, Start};
use word::path::{join, parent};

use crate::{
    named::Named,
    symbol::{ArityMap, Declaration, Id},
};

/// Where a name is written.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) from: Declaration<'a>,
    pub(crate) language: &'a Language,
    /// Its first byte; 0 is before everything that is known only after something else.
    pub(crate) at: usize,
    /// What it is the name of.
    pub(crate) role: Role,
    /// Whether it is meant as outside of its scope.
    pub(crate) outside: bool,
    /// Of how many others what is named is, when that is known and counts.
    pub(crate) arity: Option<usize>,
}

impl<'a> Site<'a> {
    /// Where something is imported in `from`.
    pub(crate) const fn new(from: Declaration<'a>, language: &'a Language) -> Self {
        Self { from, language, at: 0, role: Role::Path, outside: false, arity: None }
    }

    /// Where `named` is written in `from`, in `language`.
    pub(crate) fn named(from: Declaration<'a>, language: &'a Language, named: Named) -> Self {
        Self {
            at: named.point().byte,
            role: Role::of(named.sought()),
            outside: named.start() == Start::Outside,
            arity: named.arity(),
            ..Self::new(from, language)
        }
    }

    /// The same, where `import` has what it names.
    pub(crate) fn of(self, import: &Import) -> Self {
        Self {
            from: Declaration::of(self.from.files, import.declaration.into()),
            outside: false,
            ..self
        }
    }

    /// Where `import` itself is written.
    pub(crate) fn import(self, import: &Import) -> Self {
        Self::new(Declaration::of(self.from.files, import.declaration.into()), self.language)
    }

    /// What is around the name, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Declaration<'a>> {
        self.from.upward().skip(usize::from(self.outside))
    }

    /// The same name, as one that has what is named inside it.
    pub(crate) fn around(self) -> Self {
        Self { role: Role::Path, arity: self.arity.map(|_| 0), ..self }
    }

    /// Whether what is named here can be `one`: where a type is meant, a type of as many others as
    /// `arity` says it has. A language without classes means its modules.
    pub(crate) fn fits(self, one: &Node, arity: &ArityMap) -> bool {
        let kind = one.declaration.kind;
        let counts = self.arity.filter(|_| kind.is_type() || kind == Kind::TypeAlias);
        self.role.fits(kind, self.language)
            && counts.is_none_or(|count| arity.of(Id::of(one)) == count)
    }

    /// Which of `nodes`, of one name, is meant: a type, or, with more `left` of the name, the one
    /// thing that is called so and has members of its own.
    pub(crate) fn pick(self, nodes: &[Id], left: bool) -> Option<Id> {
        if self.role == Role::Type && !left {
            return nodes.first().copied();
        }
        let graph = self.from.files;
        let is_type = |kind: Kind| kind.is_type() || kind == Kind::TypeAlias;
        let mut others = nodes.iter().filter(|id| !is_type(graph.node(**id).declaration.kind));
        // What is in a type is of each one of it: by a name, only what is in the other is meant.
        let alone = |id: &&Id| {
            let parent = graph.node(**id).declaration.parent;
            parent.is_none_or(|parent| !graph.node(parent.into()).declaration.kind.is_type())
        };
        let found = others.clone().find(alone).or_else(|| others.next());
        found.or_else(|| nodes.first()).copied()
    }

    /// The qualified name of the module around it.
    pub(crate) fn module(self) -> Vec<String> {
        let module =
            |one: &Declaration| matches!(one.node.declaration.kind, Kind::Module | Kind::Interface);
        self.upward().find(module).map(Declaration::name).unwrap_or_default()
    }

    /// The qualified name of the namespace it is in, in its parts.
    pub(crate) fn namespace(self) -> Vec<String> {
        let separator = self.language.definition.imports.separator.as_str();
        let space = self.module().join(separator);
        let said = || self.from.names().namespace().unwrap_or_default().to_owned();
        let space = if space.is_empty() { said() } else { space };
        space.split(separator).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    /// The first part of `path`, as a member of the type around: none when it is local.
    pub(crate) fn near(self, path: &Path) -> Option<String> {
        let names = &self.language.definition.imports;
        let first = names.split(&path.text, names.member()).into_iter().next()?;
        (!self.from.is_local(Space::Value, &first, self.at)).then_some(first)
    }

    /// Where a path with no root starts from, in the file of the module `module`: the module, with
    /// those written around it in the file; the directory; or the declared namespace. None where
    /// no file is a module.
    pub(crate) fn start(self, module: &str) -> Option<String> {
        Some(match self.language.definition.imports.here {
            Here::Module => {
                let in_file =
                    self.from.upward().filter(|one| one.node.declaration.kind == Kind::Module);
                let mut names: Vec<String> =
                    in_file.map(|one| one.node.declaration.name.clone()).collect();
                names.reverse();
                join(module, &names)
            }
            Here::Directory => parent(&self.from.file().path).to_owned(),
            Here::Nothing => return None,
            Here::Namespace => module.to_owned(),
        })
    }
}

/// What a name is wanted as, where it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// A value: a function, a variable, a constant.
    Value,
    /// A type, or what a path starts with.
    Type,
    /// A member of the type around it.
    Member,
    /// That, or a value when the type has no such member.
    Near,
    /// A path to something that has members, as an import names one.
    Path,
}

impl Role {
    /// As what is named is sought: where it is not, as a path.
    pub(crate) const fn of(sought: Option<Sought>) -> Self {
        match sought {
            None => Self::Path,
            Some(Sought::Value) => Self::Value,
            Some(Sought::Type) => Self::Type,
            Some(Sought::Member) => Self::Member,
            Some(Sought::Near) => Self::Near,
        }
    }

    /// The space of the names it may be where a declaration may give them of its own: a value
    /// or a type. A member or a path is none.
    pub(crate) const fn space(self) -> Option<Space> {
        match self {
            Self::Value => Some(Space::Value),
            Self::Type => Some(Space::Type),
            Self::Path | Self::Member | Self::Near => None,
        }
    }

    /// Whether what is of `kind` can be named here, in `language`: where a type is wanted, a type,
    /// an alias, or a module where the language has no classes.
    pub(crate) fn fits(self, kind: Kind, language: &Language) -> bool {
        let module = kind == Kind::Module && language.definition.lacks("class");
        self != Self::Type || kind.is_type() || kind == Kind::TypeAlias || module
    }
}
