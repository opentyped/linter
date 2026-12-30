//! Read individual files with Stopslop's declaration queries and locally cached grammars.

use anyhow::{Context as _, Result};
use error::Error;
use lang::{Declaration, Unit, unit::declaration::Kind};
use source::{Languages, Revision};

/// Read complete, unambiguous syntax with a single parser for this batch.
pub(super) fn declarations() -> impl FnMut(&str, &[u8]) -> Result<Vec<Symbol>> {
    let mut parse = Languages::offline();
    move |path, bytes| {
        let text = str::from_utf8(bytes)
            .context(Error::invalid_argument("declaration anchors require UTF-8"))?;
        let unit = parse(path, text)?
            .context(Error::invalid_argument("no declaration parser for this file"))?;
        Symbol::collect(&unit, bytes)
    }
}

/// A declaration from a single parse. Only its persistent evidence enters the graph.
pub(super) struct Symbol {
    /// Qualified name as displayed by the code index.
    pub(super) name: String,
    /// Declaration start, counted from one.
    pub(super) line: usize,
    /// Position-independent signature including the declaring scope.
    pub(super) signature: String,
    /// Digest over this declaration's own syntax.
    pub(super) fingerprint: String,
}

impl Symbol {
    fn collect(unit: &Unit, bytes: &[u8]) -> Result<Vec<Self>> {
        if let Some(line) = unit.error {
            return Err(Error::failed_precondition(format!("syntax error at line {line}")).into());
        }
        let named = unit
            .declarations
            .iter()
            .filter(|item| !matches!(item.kind, Kind::File | Kind::Impl) && !item.name.is_empty());
        Ok(named.map(|item| Self::new(unit, item, bytes)).collect())
    }

    fn new(unit: &Unit, item: &Declaration, bytes: &[u8]) -> Self {
        let chain = scope(unit, item);
        // A method written outside its type has a receiver but no syntactic parent.
        let receiver = chain.first().and_then(|node| node.signature.owner.as_deref());
        let names = receiver.into_iter().chain(chain.iter().map(|node| node.name.as_str()));
        let span = item.source.span;
        let body = &bytes[span.start..span.end];
        let parts = std::iter::once(body).chain(item.attributes.iter().map(String::as_bytes));
        Self {
            name: names.collect::<Vec<_>>().join("."),
            line: item.lines.first.index() + 1,
            signature: signature(unit, &chain),
            fingerprint: Revision::of_parts(parts).to_string(),
        }
    }

    /// Short names are convenient on input. Always persist the full name.
    pub(super) fn matches(&self, name: &str) -> bool {
        self.name == name || self.name.strip_suffix(name).is_some_and(|scope| scope.ends_with('.'))
    }
}

fn scope<'a>(unit: &'a Unit, item: &'a Declaration) -> Vec<&'a Declaration> {
    let parent = |node: &&Declaration| node.parent.map(|id| &unit.declarations[id.index()]);
    let mut chain: Vec<_> = std::iter::successors(Some(item), parent)
        .take_while(|node| node.kind != Kind::File)
        .collect();
    chain.reverse();
    chain
}

fn identity(node: &Declaration) -> [&str; 5] {
    let signature = &node.signature;
    [
        node.kind.into(),
        &node.name,
        signature.owner.as_deref().unwrap_or_default(),
        if signature.is_static { "static" } else { "" },
        if signature.variadic { "variadic" } else { "" },
    ]
}

// Frame each component separately. The same method can occur in two trait
// implementations or in two overloaded enclosing functions.
fn signature(unit: &Unit, chain: &[&Declaration]) -> String {
    let mut parts: Vec<&str> = unit.namespaces.iter().map(String::as_str).collect();
    for node in chain {
        let signature = &node.signature;
        parts.extend(identity(node));
        if node.kind == Kind::Impl {
            parts.extend(signature.implements.iter().map(String::as_str));
        }
        for param in &signature.params {
            parts.push(param.written.as_ref().map_or("", |kind| kind.text.as_str()));
        }
    }
    Revision::of_parts(parts.into_iter().map(str::as_bytes)).to_string()
}
