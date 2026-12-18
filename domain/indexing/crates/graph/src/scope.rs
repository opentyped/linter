//! Where names mean something: a file, a module, a type, a function.

use std::iter::{once, successors};

use lang::{Binding, Gives, Kind, Language, Names, Node, Space};

use crate::{File, code::Code, found::Found};

/// A place in the code, with names of its own.
#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) code: &'a Code<'a>,
    pub(crate) node: &'a Node,
}

impl<'a> Scope<'a> {
    /// What `node` is in `code`.
    pub(crate) fn of(code: &'a Code<'a>, node: u32) -> Self {
        Self { code, node: &code.graph.nodes[node as usize] }
    }

    /// Where `nodes` of `code` are, all of one name, and that in full.
    pub(crate) fn found(code: &Code, nodes: &[u32]) -> Found {
        let name = nodes.first().map(|node| Scope::of(code, *node).name()).unwrap_or_default();
        Found { name, ..code.symbols.found(nodes) }
    }

    pub(crate) fn file(self) -> &'a File {
        &self.code.graph.files[self.node.file as usize]
    }

    /// What its file names.
    pub(crate) fn names(self) -> &'a Names {
        &self.code.names[self.node.file as usize]
    }

    /// It and those around it, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Self> {
        successors(Some(self), |one| one.node.parent.map(|parent| Self::of(one.code, parent)))
    }

    /// Whether `name`, at the byte `at`, is one of its own, or of what is around it: a parameter, a
    /// variable. It hides what is declared outside.
    pub(crate) fn is_local(self, space: Space, name: &str, at: usize) -> bool {
        let locals = &self.names().locals;
        self.upward().any(|Self { node, .. }| {
            let mut params = node.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name)
                || locals
                    .get(&(node.id, space, name.to_owned()))
                    .is_some_and(|known| known.iter().any(|bytes| bytes.contains(&at)))
        })
    }

    /// The imports right in it that give `name`.
    pub(crate) fn given(self, name: &str) -> Vec<&'a Binding> {
        self.code.given.get(&(self.node.id, name)).cloned().unwrap_or_default()
    }

    /// The innermost imports that give `name` its meaning. When one place has several, one of them
    /// does, by what is there when it runs or is built.
    pub(crate) fn bindings(self, name: &str) -> Vec<&'a Binding> {
        self.upward().map(|one| one.given(name)).find(|given| !given.is_empty()).unwrap_or_default()
    }

    /// The imports that make everything in a module known here, of those that may give `name`: what
    /// a file exports without a name is not among all it has.
    pub(crate) fn opening(self, name: &str) -> impl Iterator<Item = &'a Binding> {
        let language = self.file().language.as_ref();
        let nameless = language.and_then(|one| one.imports().names.nameless.as_ref());
        let is = nameless.is_none_or(|nameless| nameless != name);
        let around: Vec<u32> = self.upward().map(|one| one.node.id).collect();
        let name = name.to_owned();
        self.names().bindings.iter().filter(move |one| {
            let opens = matches!(one.gives, Gives::All) && around.contains(&one.within);
            opens && is && !one.but.contains(&name)
        })
    }

    /// The member `name` of the type it is in, or of one around that.
    pub(crate) fn member(self, name: &str) -> Option<u32> {
        let types = |one: &Self| one.node.kind.is_type() || one.node.kind == Kind::Impl;
        self.upward().filter(types).find_map(|of| {
            let around = of.upward().filter(|one| one.node.parent.is_some());
            let mut names: Vec<&str> =
                once(name).chain(around.map(|one| one.node.name.as_str())).collect();
            names.reverse();
            self.code.declarations.by_file.get(&(self.node.file, names)).copied()
        })
    }

    /// It and what it is in inside its file, by their names, the outermost first; of a file, nothing.
    pub(crate) fn around(self) -> Vec<&'a str> {
        let around = self.upward().filter(|one| one.node.parent.is_some());
        let mut names: Vec<&str> = around.map(|one| one.node.name.as_str()).collect();
        names.reverse();
        names
    }

    /// Its whole name; of a file, that of its namespace.
    pub(crate) fn name(self) -> Vec<String> {
        let own = self.around().into_iter().map(str::to_owned);
        self.names().namespace.clone().into_iter().chain(own).collect()
    }
}

/// What a name is wanted as, where it is written.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// A path to something that has members, as an import names one.
    Path,
    /// Something of a space: a type, a value, a member.
    Name(Space),
}

impl Wanted {
    /// As what is named is said to be: without a space, a path.
    pub(crate) fn of(space: Option<Space>) -> Self {
        space.map_or(Self::Path, Self::Name)
    }
}

/// Where a name is written.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) scope: Scope<'a>,
    pub(crate) language: &'a Language,
    /// Its first byte; 0 is before everything that is known only after something else.
    pub(crate) at: usize,
    /// What it is the name of.
    pub(crate) wanted: Wanted,
    /// Whether it is meant as outside of its scope.
    pub(crate) outside: bool,
    /// Of how many others what is named is, when that is known and counts.
    pub(crate) arity: Option<usize>,
}

impl<'a> Site<'a> {
    /// Where something is imported in `scope`.
    pub(crate) const fn new(scope: Scope<'a>, language: &'a Language) -> Self {
        Self { scope, language, at: 0, wanted: Wanted::Path, outside: false, arity: None }
    }

    /// The same, where `binding` has what it names.
    pub(crate) fn of(self, binding: &Binding) -> Self {
        Self { scope: Scope::of(self.scope.code, binding.within), outside: false, ..self }
    }

    /// Where `binding` itself is written.
    pub(crate) fn import(self, binding: &Binding) -> Self {
        Self::new(Scope::of(self.scope.code, binding.within), self.language)
    }

    /// What is around the name, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Scope<'a>> {
        self.scope.upward().skip(usize::from(self.outside))
    }

    /// The same name, as one that has what is named inside it.
    pub(crate) fn around(self) -> Self {
        Self { wanted: Wanted::Path, arity: self.arity.map(|_| 0), ..self }
    }

    /// Whether what is named here can be `one`: where a type is meant, a type of as many others. A
    /// language without classes means its modules.
    pub(crate) fn fits(self, one: Scope) -> bool {
        let kind = one.node.kind;
        let is_type = kind.is_type() || kind == Kind::TypeAlias;
        let module = kind == Kind::Module && self.language.lacks("class");
        let counts = self.arity.filter(|_| is_type);
        (self.wanted != Wanted::Name(Space::Type) || is_type || module)
            && counts.is_none_or(|arity| one.code.symbols.arity(one.node.id) == arity)
    }

    /// Which of `nodes`, of one name, is meant: a type, or, with more `left` of the name, the one
    /// thing that is called so and has members of its own.
    pub(crate) fn pick(self, nodes: &[u32], left: bool) -> Option<u32> {
        if self.wanted == Wanted::Name(Space::Type) && !left {
            return nodes.first().copied();
        }
        let graph = self.scope.code.graph;
        let is_type = |kind: Kind| kind.is_type() || kind == Kind::TypeAlias;
        let mut others = nodes.iter().filter(|id| !is_type(graph.nodes[**id as usize].kind));
        // What is in a type is of each one of it: by a name, only what is in the other is meant.
        let alone = |id: &&u32| {
            let parent = graph.nodes[**id as usize].parent;
            parent.is_none_or(|parent| !graph.nodes[parent as usize].kind.is_type())
        };
        let found = others.clone().find(alone).or_else(|| others.next());
        found.or_else(|| nodes.first()).copied()
    }

    /// The whole name of the module around it.
    pub(crate) fn home(self) -> Vec<String> {
        let module = |one: &Scope| matches!(one.node.kind, Kind::Module | Kind::Interface);
        self.upward().find(module).map(Scope::name).unwrap_or_default()
    }

    /// The whole name of the namespace it is in, in its parts.
    pub(crate) fn namespace(self) -> Vec<String> {
        let separator = self.language.imports().separator.as_str();
        let home = self.home().join(separator);
        let said = || self.scope.names().namespace.clone().unwrap_or_default();
        let home = if home.is_empty() { said() } else { home };
        home.split(separator).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }
}

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}
