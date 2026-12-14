use std::sync::Arc;

use anyhow::{Context as _, Result, bail};
use tree_sitter::{
    Query, WasmStore,
    wasmtime::{Engine, Module},
};

use crate::{
    Kind, Shape,
    definition::{Definition, Grammar},
};

/// A language ready to read files with.
#[derive(Debug)]
pub struct Language {
    pub(crate) manifest: Definition,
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
        use Role::{Attribute, Owner, Param, Private, Public, Returns, Test};
        matches!(self, Attribute | Owner | Param | Private | Public | Returns | Test)
    }
}

/// What a name is the name of. A parameter `wallet` hides no type `wallet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Space {
    Value,
    Type,
    /// A member of the type around it: `self.save`, or just `save` in Java.
    Member,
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
    /// The namespace or package the file is in.
    Namespace,
    /// Where a call's arguments start: what it calls is before.
    Arguments,
    Returns,
    Param,
    Type,
    Test,
    Import,
    /// A file, by its path from the one that names it.
    File,
    /// A module in a file of its own that is test code.
    TestModule,
    /// Beside an import: it is of everything in there.
    Open,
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
            match (roles.contains(&role), self.without.iter().any(|without| without == word)) {
                (false, false) => bail!("nothing captures `@{word}`, and it is not in `without`"),
                (true, true) => bail!("`{word}` is in `without`, and captured"),
                _ => {}
            }
        }
        let odd = self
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
        &self.manifest.name
    }

    /// The language of `manifest`, each of its grammars read by `load`.
    ///
    /// # Errors
    ///
    /// When a grammar does not load, or the query does not fit it.
    pub fn new(
        engine: &Engine,
        manifest: Definition,
        load: impl Fn(&str) -> Result<Vec<u8>>,
    ) -> Result<Arc<Self>> {
        let dialect = |grammar: &Grammar| {
            let dialect = Dialect::new(engine, &manifest, grammar, &load(&grammar.module)?);
            dialect.with_context(|| format!("{}: {}", manifest.name, grammar.module))
        };
        let dialects = manifest.grammars.iter().map(dialect).collect::<Result<_>>()?;
        Ok(Arc::new(Self { manifest, dialects }))
    }

    /// What files ending in `extension` are read with, when they are its.
    pub(crate) fn dialect(&self, extension: &str) -> Option<&Dialect> {
        let reads = |dialect: &&Dialect| dialect.extensions.iter().any(|known| known == extension);
        self.dialects.iter().find(reads)
    }

    /// What it shares files with: its family's name, or its own.
    pub(crate) fn family(&self) -> &str {
        self.manifest.family.as_deref().unwrap_or(&self.manifest.name)
    }
}

impl Dialect {
    fn new(engine: &Engine, manifest: &Definition, grammar: &Grammar, wasm: &[u8]) -> Result<Self> {
        let name = grammar_name(engine, wasm).context("is not a grammar")?;
        let loaded = WasmStore::new(engine)?.load_language(&name, wasm)?;
        let query = Query::new(&loaded, &format!("{}{}", manifest.query.text, grammar.query))?;
        let roles = query.capture_names().iter().map(|name| role(name));
        let roles = roles.collect::<Result<Vec<_>>>()?;
        manifest.complete(&roles)?;
        Ok(Self { extensions: grammar.extensions.clone(), grammar: loaded, query, roles })
    }
}

fn role(capture: &str) -> Result<Role> {
    Ok(match capture {
        "name" => Role::Name,
        "alias" => Role::Alias,
        "public" => Role::Public,
        "private" => Role::Private,
        "of" => Role::Of,
        "owner" => Role::Owner,
        "local" => Role::Local(Space::Value),
        "local.type" => Role::Local(Space::Type),
        "namespace" => Role::Namespace,
        "arguments" => Role::Arguments,
        "attribute" => Role::Attribute,
        "returns" => Role::Returns,
        "param" => Role::Param,
        "type" => Role::Type,
        "test" => Role::Test,
        "import" => Role::Import,
        "open" => Role::Open,
        "import.file" => Role::File,
        "test.module" => Role::TestModule,
        "reference" => Role::Reference(Space::Value),
        "reference.member" => Role::Reference(Space::Member),
        "reference.type" => Role::Reference(Space::Type),
        "tokens" => Role::Tokens,
        "not" => Role::Not,
        _ if capture.starts_with('_') => Role::Nothing,
        _ => match (capture.parse(), capture.parse()) {
            (Ok(kind), _) => Role::Declares(kind),
            (_, Ok(shape)) => Role::Shapes(shape),
            _ => bail!("`@{capture}` is no kind, no shape and nothing said of a node"),
        },
    })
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
