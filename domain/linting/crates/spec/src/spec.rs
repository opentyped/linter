use std::{collections::BTreeMap, str::FromStr};

use crate::{
    address::Address,
    connection::Connection,
    document::Document,
    keyword::Keyword,
    layer::{Chain, Layer, Level},
    layers::Layers,
    line::Line,
    literal::Literal,
    mistake::Mistake,
    module::Module,
    node::Node,
    rule::{Check, Rule},
    rules::Rules,
    scope::Scope,
};

/// The modules, layers, connections, checks and scopes in `stopslop.spec`. A check may
/// call a rule it does not declare until the spec is [`finished`](Spec::finished).
#[derive(Clone, Debug, Default)]
pub struct Spec {
    languages: Vec<Address>,
    architects: Vec<Address>,
    rules: Rules,
    layers: Vec<Layer>,
    connections: Vec<Connection>,
    checks: Vec<Check>,
    ignores: Vec<Scope>,
    tests: Vec<Scope>,
}

impl Spec {
    /// Its path, from the root.
    // stopslop:allow once -- a rule is compiled apart, and knows nothing of this
    pub const FILE: &str = ".stopslop/stopslop.spec";

    /// The languages, in the order written.
    #[must_use]
    pub fn languages(&self) -> &[Address] {
        &self.languages
    }

    /// The architects of the repository's own, in the order written.
    #[must_use]
    pub fn architects(&self) -> &[Address] {
        &self.architects
    }

    /// The rules.
    #[must_use]
    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The outermost layers.
    #[must_use]
    pub fn layers(&self) -> Layers<'_> {
        Layers(&self.layers)
    }

    /// Declared runtime calls in the order written.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Every check, at any depth, in the order written.
    #[must_use]
    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    /// What is not looked at.
    #[must_use]
    pub fn ignores(&self) -> &[Scope] {
        &self.ignores
    }

    /// What more is test code.
    #[must_use]
    pub fn tests(&self) -> &[Scope] {
        &self.tests
    }

    /// Where every module it names is: the languages', then the rules'.
    pub fn modules(&self) -> impl Iterator<Item = Module<'_>> {
        let rules = self.rules.iter().map(Rule::module);
        let languages = self.languages.iter().map(|language| Module::Language(language.as_str()));
        languages.chain(rules)
    }

    /// The checks whose rule it does not declare.
    pub fn undeclared(&self) -> impl Iterator<Item = &Check> {
        self.checks.iter().filter(|check| !self.rules.contains(check.rule()))
    }

    /// It, finished: every check calls a rule it declares.
    ///
    /// # Errors
    ///
    /// Identify the first check whose rule has no declaration.
    pub fn finished(self) -> Result<Self, Mistake> {
        let mistake = self.undeclared().next().map(|check| {
            let name = check.rule().as_str();
            let reason = format!("no `rule {name:?} \"<url>\"` is declared");
            let reason = if !name.is_empty()
                && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            {
                format!("{reason}. For a bundled rule, run `stopslop add {name}`")
            } else {
                reason
            };
            Mistake::new(check.line(), reason)
        });
        mistake.map_or(Ok(self), Err)
    }
}

/// Reads `nodes`, inside the layers of `around`, the innermost of which that says one is as general as
/// `level`; gives the layers among them, beside each other.
fn read_nodes(
    spec: &mut Spec,
    nodes: &[Node],
    around: &Chain,
    level: Option<Level>,
) -> Result<Vec<Layer>, Mistake> {
    let mut layers: Vec<Layer> = Vec::new();
    for &node in nodes {
        match node.keyword() {
            Some(Keyword::Model) => {
                return Err(node.refuse(
                    "`model` is not said here since 0.1.4, as `search` has its own: remove it",
                ));
            }
            Some(keyword) if !around.is_top() && !keyword.said_inside() => {
                return Err(node.refuse(format!("`{keyword}` belongs outside every layer")));
            }
            Some(Keyword::Layer) => {
                let layer = Layer::read(node, level)?;
                let inner =
                    read_nodes(spec, &node.inside(), &around.plus(layer.name()), layer.level())?;
                add_layer(&mut layers, node, layer.holding(inner))?;
            }
            Some(Keyword::Language) => add_address(&mut spec.languages, node)?,
            Some(Keyword::Architect) => add_address(&mut spec.architects, node)?,
            Some(Keyword::Rule) => spec.rules.add(Rule::read(node)?)?,
            Some(Keyword::Ignore) => spec.ignores.push(Scope::justified(node)?),
            Some(Keyword::Tests) => spec.tests.push(Scope::read(node)?),
            Some(Keyword::Connect) => Connection::add(&mut spec.connections, node)?,
            // In a layer, `describe` is what the layer says of itself, and the layer has read it.
            Some(Keyword::Describe) if !around.is_top() => {}
            // At the top, `describe` is a check, of a rule nobody declares.
            Some(Keyword::Describe) | None => spec.checks.push(Check::read(node, around)?),
        }
    }
    Ok(layers)
}

/// Adds the address that `node`, a `language` or `architect` line, names to `all`, where it is not yet.
fn add_address(all: &mut Vec<Address>, node: Node) -> Result<(), Mistake> {
    let address = Address::read(node)?;
    if all.iter().any(|known| known.as_str() == address.as_str()) {
        return Err(node.refuse(format!("{} `{address}` is given twice", node.word())));
    }
    all.push(address);
    Ok(())
}

/// Adds `layer`, which `node` declares, to `layers`, those beside it, where none is called as it is.
fn add_layer(layers: &mut Vec<Layer>, node: Node, layer: Layer) -> Result<(), Mistake> {
    if layers.iter().any(|known| known.name() == layer.name()) {
        return Err(node.refuse(format!("layer `{}` is defined twice", layer.name())));
    }
    layers.push(layer);
    Ok(())
}

/// A spec is read from its text.
impl FromStr for Spec {
    type Err = Mistake;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse(&Document::read(text)?.nodes())
    }
}

fn parse(nodes: &[Node]) -> Result<Spec, Mistake> {
    let mut spec = Spec::default();
    spec.layers = read_nodes(&mut spec, nodes, &Chain::default(), None)?;
    Ok(spec)
}

/// Replace module addresses once per declaration and return the text and number changed.
/// Preserve every byte outside the replaced arguments.
///
/// # Errors
/// Reject invalid specs and any result that does not name the intended modules.
pub fn replace(
    text: &str,
    addresses: &BTreeMap<String, String>,
) -> Result<(String, usize), Mistake> {
    let document = Document::read(text)?;
    let nodes = document.nodes();
    let before = parse(&nodes)?;
    let edit = |node: Node<'_>| {
        let ((Keyword::Language, [entry]) | (Keyword::Rule, [_, entry])) =
            (node.keyword()?, node.kdl.entries())
        else {
            return None;
        };
        let from = entry.value().as_string()?;
        let to = addresses.get(from).filter(|to| *to != from)?;
        let span = entry.span();
        Some((span.offset()..span.offset() + span.len(), Literal(to)))
    };
    let mut result = text.to_owned();
    let mut changed = 0;
    // Work backwards so every span still refers to the original bytes.
    for (range, value) in nodes.into_iter().rev().filter_map(edit) {
        result.replace_range(range, &value.to_string());
        changed += 1;
    }
    let after = result.parse::<Spec>()?;
    let expected = before
        .modules()
        .map(Module::address)
        .map(|from| addresses.get(from).map_or(from, String::as_str));
    if after.modules().map(Module::address).ne(expected) {
        return Err(Mistake::new(Line::at(text, 0), "module addresses differ after replacement"));
    }
    Ok((result, changed))
}
