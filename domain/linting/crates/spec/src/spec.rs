use std::str::FromStr;

use crate::{
    address::Address,
    document::Document,
    keyword::Keyword,
    layer::{Chain, Layer, Level},
    layers::Layers,
    mistake::Mistake,
    module::Module,
    node::Node,
    rule::{Check, Rule},
    rules::Rules,
    scope::Scope,
};

/// What `stopslop.spec` says, as read: the modules it names, its layers, its checks, and what is left out. A check may
/// call a rule it does not declare, until it is [`finished`](Spec::finished).
#[derive(Clone, Debug, Default)]
pub struct Spec {
    languages: Vec<Address>,
    architects: Vec<Address>,
    rules: Rules,
    layers: Vec<Layer>,
    checks: Vec<Check>,
    ignores: Vec<Scope>,
    tests: Vec<Scope>,
}

impl Spec {
    /// Its path, from the root.
    // stopslop:allow once -- a rule is compiled apart, and knows nothing of this
    pub const FILE: &str = "stopslop/stopslop.spec";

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

    /// It, finished: every check calls a rule it declares.
    ///
    /// # Errors
    ///
    /// At the first check that does not: `` stopslop.spec:2: no `rule "names" "<url>"` is declared: stopslop add names ``.
    pub fn finished(self) -> Result<Self, Mistake> {
        let mistake = self.undeclared().next().map(|check| {
            Mistake::new(
                check.line(),
                format!("no `rule \"{0}\" \"<url>\"` is declared: stopslop add {0}", check.rule()),
            )
        });
        mistake.map_or(Ok(self), Err)
    }

    /// Reads `nodes`, inside the layers of `around`, the innermost of which that says one is as general as
    /// `level`; gives the layers among them, beside each other.
    fn read(
        &mut self,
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
                        self.read(&node.inside(), &around.plus(layer.name()), layer.level())?;
                    add_layer(&mut layers, node, layer.holding(inner))?;
                }
                Some(Keyword::Language) => add_address(&mut self.languages, node)?,
                Some(Keyword::Architect) => add_address(&mut self.architects, node)?,
                Some(Keyword::Rule) => self.rules.add(Rule::read(node)?)?,
                Some(Keyword::Ignore) => self.ignores.push(Scope::justified(node)?),
                Some(Keyword::Tests) => self.tests.push(Scope::read(node)?),
                // In a layer, `describe` is what the layer says of itself, and the layer has read it.
                Some(Keyword::Describe) if !around.is_top() => {}
                // At the top, `describe` is a check, of a rule nobody declares.
                Some(Keyword::Describe) | None => self.checks.push(Check::read(node, around)?),
            }
        }
        Ok(layers)
    }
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
        let document = Document::read(text)?;
        let mut spec = Self::default();
        spec.layers = spec.read(&document.nodes(), &Chain::default(), None)?;
        Ok(spec)
    }
}
