use std::str::FromStr;

use crate::{
    address::Address,
    check::Check,
    document::Document,
    keyword::Keyword,
    layer::{Chain, Layer, Level},
    layers::Layers,
    module::Module,
    node::Node,
    refusal::Refusal,
    rule::Rule,
    rules::Rules,
    scope::Scope,
};

/// A spec as read, whose checks may still call rules it does not declare.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    languages: Vec<Address>,
    architects: Vec<Address>,
    rules: Rules,
    layers: Vec<Layer>,
    checks: Vec<Check>,
    ignores: Vec<Scope>,
    tests: Vec<Scope>,
}

impl Draft {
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

    /// Reads `nodes`, inside the layers of `around`, the innermost of which that says one is as general as
    /// `level`; gives the layers among them.
    fn read_nodes(
        &mut self,
        nodes: &[Node],
        around: &Chain,
        level: Option<Level>,
    ) -> Result<Vec<Layer>, Refusal> {
        let mut layers: Vec<Layer> = Vec::new();
        for node in nodes {
            self.read_node(*node, around, level, &mut layers)?;
        }
        Ok(layers)
    }

    /// Reads `node`, inside the layers of `around`, as `read_nodes` does; a layer goes to `layers`, those beside it.
    fn read_node(
        &mut self,
        node: Node,
        around: &Chain,
        level: Option<Level>,
        layers: &mut Vec<Layer>,
    ) -> Result<(), Refusal> {
        match Keyword::of(node.word()) {
            Some(Keyword::Model) => {
                return Err(node.refuse(
                    "`model` is not said here since 0.1.4, as `search` has its own: remove it",
                ));
            }
            Some(keyword) if !around.names().is_empty() && !keyword.said_inside() => {
                return Err(
                    node.refuse(format!("`{}` belongs outside every layer", keyword.as_str()))
                );
            }
            Some(Keyword::Layer) => {
                let layer = Layer::read(node, level)?;
                // The layer has read its `describe`.
                let inner: Vec<Node> = node
                    .inside()
                    .into_iter()
                    .filter(|inner| inner.word() != Keyword::Describe.as_str())
                    .collect();
                let inner = self.read_nodes(&inner, &around.plus(layer.name()), layer.level())?;
                if layers.iter().any(|known| known.name() == layer.name()) {
                    return Err(node.refuse(format!("layer `{}` is defined twice", layer.name())));
                }
                layers.push(layer.holding(inner));
            }
            Some(Keyword::Language) => add_address(&mut self.languages, node)?,
            Some(Keyword::Architect) => add_address(&mut self.architects, node)?,
            Some(Keyword::Rule) => self.rules.add(Rule::read(node)?)?,
            Some(Keyword::Ignore) => self.ignores.push(Scope::justified(node)?),
            Some(Keyword::Tests) => self.tests.push(Scope::read(node)?),
            // At the top, `describe` is a check, of a rule nobody declares.
            Some(Keyword::Describe) | None => self.checks.push(Check::read(node, around)?),
        }
        Ok(())
    }
}

/// Adds the address that `node`, a `language` or `architect` line, names to `all`, where it is not yet.
fn add_address(all: &mut Vec<Address>, node: Node) -> Result<(), Refusal> {
    let address = Address::read(node)?;
    if all.iter().any(|known| known.as_str() == address.as_str()) {
        return Err(node.refuse(format!("{} `{address}` is given twice", node.word())));
    }
    all.push(address);
    Ok(())
}

/// A spec is read from its text.
impl FromStr for Draft {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let document = Document::read(text)?;
        let mut draft = Self::default();
        draft.layers = draft.read_nodes(&document.nodes(), &Chain::default(), None)?;
        Ok(draft)
    }
}
