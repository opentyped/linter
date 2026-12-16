use std::sync::Arc;

use anyhow::{Context as _, Result, bail};
use tree_sitter::{
    Query, WasmStore,
    wasmtime::{Engine, Module},
};

use crate::{
    Kind, Shape,
    definition::{Definition, Grammar, Imports, Packaging},
};

/// A language ready to read files with.
#[derive(Debug)]
pub struct Language {
    pub(crate) definition: Definition,
    dialects: Vec<Dialect>,
}

/// A grammar, loaded.
#[derive(Debug)]
pub(crate) struct Dialect {
    extensions: Vec<String>,
    pub(crate) grammar: tree_sitter::Language,
    pub(crate) query: Query,
    /// What each capture of the query is, by index.
    pub(crate) roles: Vec<Role>,
}

impl Role {
    /// Whether it says something of a node.
    pub(crate) const fn says(self) -> bool {
        use Role::{Attribute, Derives, Implements, Owner, Param, Private, Public, Returns, Test};
        matches!(
            self,
            Attribute | Derives | Implements | Owner | Param | Private | Public | Returns | Test
        )
    }
}

/// What a name is the name of. A parameter `wallet` hides no type `wallet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    /// A value: a function, a variable, a constant.
    Value,
    /// A type, or what a path starts with.
    Type,
    /// A member of the type around it: `self.save`, or just `save`.
    Member,
    /// That, or a value when the type has no such member.
    Near,
}

// linter:allow twins -- what a query can say of code is what a spec can ask of it
/// What a capture says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Role {
    Declares(Kind),
    Shapes(Shape),
    /// What an earlier pattern said this syntax is, it is not.
    Not,
    Name,
    Alias,
    Public,
    Private,
    Attribute,
    /// The node something is said of, when it is neither around it nor after it.
    Of,
    /// The type a method is written for, when it is written outside it.
    Owner,
    /// A name the node gives to a value or type of its own: it hides what is declared
    /// outside.
    Local(Space),
    /// Syntax whose [`Self::Local`]s are known only after [`Self::Since`], to the end of
    /// [`Self::Until`]: `view` in `let view = view();`, where the second is the function.
    Locals,
    Since,
    Until,
    /// Code that is given something whose members it names as its own, before all that is around it: a
    /// lambda or a function with a receiver. What a name is there, its syntax does not say.
    Given,
    /// What the grammar takes for something it is not, and says nothing of. Where another pattern has
    /// a `@_name` for it, that knows what it is.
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
    File,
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
    Reference(Space),
    /// Tokens with no syntax of their own, a macro's arguments: paths in them are read.
    Tokens,
    /// Only there for the query's own predicates: `@_x`.
    Nothing,
}

impl Definition {
    /// Whether `roles` have every kind and shape but those it is `without`: what makes a rule
    /// work the same in every language.
    fn complete(&self, roles: &[Role]) -> Result<()> {
        let kinds = Kind::ALL.iter().filter(|kind| **kind != Kind::File);
        let kinds = kinds.map(|kind| (kind.as_str(), Role::Declares(*kind)));
        let shapes = Shape::ALL.iter().map(|shape| (shape.as_str(), Role::Shapes(*shape)));
        for (word, role) in kinds.chain(shapes) {
            match (roles.contains(&role), self.query.without.iter().any(|without| without == word))
            {
                (false, false) => bail!("nothing captures `@{word}`, and it is not in `without`"),
                (true, true) => bail!("`{word}` is in `without`, and captured"),
                _ => {}
            }
        }
        let odd = self
            .query
            .without
            .iter()
            .find(|word| word.parse::<Kind>().is_err() && word.parse::<Shape>().is_err());
        odd.map_or(Ok(()), |word| bail!("`without` names `{word}`, which is no kind or shape"))
    }
}

impl Language {
    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.definition.name
    }

    /// The language of `definition`, each of its grammars read by `load`.
    ///
    /// # Errors
    ///
    /// When a grammar does not load, or the query does not fit it.
    pub fn new(
        engine: &Engine,
        definition: Definition,
        load: impl Fn(&str, &str) -> Result<Vec<u8>>,
    ) -> Result<Arc<Self>> {
        let dialect = |grammar: &Grammar| {
            let Grammar { module, sha256, extensions, query } = grammar;
            let query = format!("{}{query}", definition.query.text);
            let dialect = Dialect::new(engine, &load(module, sha256)?, &query);
            let dialect = dialect.with_context(|| format!("{}: {module}", definition.name))?;
            definition.complete(&dialect.roles)?;
            Ok(Dialect { extensions: extensions.clone(), ..dialect })
        };
        let dialects = definition.grammars.iter().map(dialect).collect::<Result<_>>()?;
        Ok(Arc::new(Self { definition, dialects }))
    }

    /// What files ending in `extension` are read with, when they are its.
    pub(crate) fn dialect(&self, extension: &str) -> Option<&Dialect> {
        let reads = |dialect: &&Dialect| dialect.extensions.iter().any(|known| known == extension);
        self.dialects.iter().find(reads)
    }

    /// How its imports become files.
    #[must_use]
    pub fn imports(&self) -> &Imports {
        &self.definition.imports
    }

    /// What marks a directory of code that was installed or built.
    #[must_use]
    pub fn installed(&self) -> &[String] {
        &self.definition.installed
    }

    /// What its files' names end in that only say what is in another.
    #[must_use]
    pub fn aside(&self) -> &[String] {
        &self.definition.aside
    }

    /// How its packages are known, when any say so.
    #[must_use]
    pub fn packaging(&self) -> Option<&Packaging> {
        self.definition.package.as_ref()
    }

    /// Whether files ending in `extension` are its.
    #[must_use]
    pub fn speaks(&self, extension: &str) -> bool {
        self.dialect(extension).is_some()
    }

    /// Whether a file is one with the directory of its name.
    #[must_use]
    pub fn joins(&self) -> bool {
        self.definition.joins()
    }

    /// Whether its syntax says each `kind` there is.
    #[must_use]
    pub fn tells(&self, kind: Kind) -> bool {
        !self.definition.query.partial.contains(&kind)
    }

    /// Whether it has no such kind or shape at all, by its word.
    #[must_use]
    pub fn lacks(&self, word: &str) -> bool {
        self.definition.query.without.iter().any(|without| without == word)
    }

    /// What it shares files with: its family's name, or its own.
    #[must_use]
    pub fn family(&self) -> &str {
        self.definition.family.as_deref().unwrap_or(&self.definition.name)
    }
}

impl Dialect {
    /// The grammar that is `wasm`, for files of no extension yet.
    fn new(engine: &Engine, wasm: &[u8], query: &str) -> Result<Self> {
        let name = grammar_name(engine, wasm).context("is not a grammar")?;
        let loaded = WasmStore::new(engine)?.load_language(&name, wasm)?;
        let query = Query::new(&loaded, query)?;
        let roles = query.capture_names().iter().map(|name| Role::read(name));
        let roles = roles.collect::<Result<Vec<_>>>()?;
        Ok(Self { extensions: Vec::new(), grammar: loaded, query, roles })
    }
}

impl Role {
    /// What `capture` says.
    fn read(capture: &str) -> Result<Self> {
        Ok(match capture {
            "name" => Self::Name,
            "alias" => Self::Alias,
            "public" => Self::Public,
            "private" => Self::Private,
            "of" => Self::Of,
            "owner" => Self::Owner,
            "local" => Self::Local(Space::Value),
            "local.type" => Self::Local(Space::Type),
            "locals" => Self::Locals,
            "locals.since" => Self::Since,
            "locals.until" => Self::Until,
            "given" => Self::Given,
            "broken" => Self::Broken,
            "namespace" => Self::Namespace,
            "arguments" => Self::Arguments,
            "rest" => Self::Rest,
            "attribute" => Self::Attribute,
            "returns" => Self::Returns,
            "returns.of" => Self::ReturnsOf,
            "implements" => Self::Implements,
            "derives" => Self::Derives,
            "param" => Self::Param,
            "param.of" => Self::ParamOf,
            "type" => Self::Type,
            "test" => Self::Test,
            "import" => Self::Import,
            "open" => Self::Open,
            "shared" => Self::Shared,
            "but" => Self::But,
            "passed" => Self::Passed,
            "export" => Self::Export,
            "nameless" => Self::Nameless,
            "import.file" => Self::File,
            "test.module" => Self::TestModule,
            "reference" => Self::Reference(Space::Value),
            "reference.member" => Self::Reference(Space::Member),
            "reference.near" => Self::Reference(Space::Near),
            "reference.type" => Self::Reference(Space::Type),
            "tokens" => Self::Tokens,
            "not" => Self::Not,
            _ if capture.starts_with('_') => Self::Nothing,
            _ => match (capture.parse(), capture.parse()) {
                (Ok(kind), _) => Self::Declares(kind),
                (_, Ok(shape)) => Self::Shapes(shape),
                _ => bail!("`@{capture}` is no kind, no shape and nothing said of a node"),
            },
        })
    }
}

/// The grammar's own name: its module exports the function `tree_sitter_<name>`, beside
/// those of its scanner, `tree_sitter_<name>_external_scanner_…`.
fn grammar_name(engine: &Engine, wasm: &[u8]) -> Option<String> {
    let module = Module::new(engine, wasm).ok()?;
    let mut names = module.exports().filter_map(|export| {
        let name = export.name().strip_prefix("tree_sitter_")?;
        let plain = export.ty().func().is_some_and(|of| of.params().len() == 0);
        (plain && !name.contains("_external_scanner_")).then(|| name.to_owned())
    });
    names.next()
}
