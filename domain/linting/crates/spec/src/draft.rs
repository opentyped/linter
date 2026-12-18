use std::str::FromStr;

use config::Level;

use crate::{
    architect::Architect, chain::Chain, check::Check, checks::Checks, document::Document,
    ignore::Ignore, language::Language, layer::Layer, layers::Layers, location::Location,
    module::Module, node::Node, refusal::Refusal, rule::Rule, rules::Rules, tests::Tests,
    word::Word,
};

/// A spec as read, whose checks may still call rules it does not declare.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    languages: Vec<Language>,
    architects: Vec<Architect>,
    rules: Rules,
    layers: Vec<Layer>,
    checks: Checks,
    ignores: Vec<Ignore>,
    tests: Vec<Tests>,
}

impl Draft {
    /// The languages, in the order written.
    #[must_use]
    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    /// The architects of the repository's own, in the order written.
    #[must_use]
    pub fn architects(&self) -> &[Architect] {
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
        Layers::from(&self.layers[..])
    }

    /// Every check, at any depth, in the order written.
    #[must_use]
    pub fn checks(&self) -> &Checks {
        &self.checks
    }

    /// What is not looked at.
    #[must_use]
    pub fn ignores(&self) -> &[Ignore] {
        &self.ignores
    }

    /// What more is test code.
    #[must_use]
    pub fn tests(&self) -> &[Tests] {
        &self.tests
    }

    /// Where every module it names is: the languages', then the rules'.
    pub fn modules(&self) -> impl Iterator<Item = Module<'_>> {
        let rules = self.rules.iter().map(Rule::module);
        self.languages.iter().map(Language::module).chain(rules)
    }

    /// The checks whose rule it does not declare.
    pub fn undeclared(&self) -> impl Iterator<Item = &Check> {
        self.checks.undeclared(&self.rules)
    }

    /// Reads `nodes`, inside the layers of `around`, the innermost of which that says one is as general as
    /// `level`; gives the layers among them.
    fn read_lines(
        &mut self,
        nodes: &[Node],
        around: &Chain,
        level: Option<Level>,
    ) -> Result<Vec<Layer>, Refusal> {
        let mut layers: Vec<Layer> = Vec::new();
        for node in nodes {
            let Some(layer) = self.read_line(*node, around, level)? else { continue };
            if layers.iter().any(|known| known.name() == layer.name()) {
                return Err(node.refuse(format!("layer `{}` is defined twice", layer.name())));
            }
            layers.push(layer);
        }
        Ok(layers)
    }

    /// Reads `node`, inside the layers of `around`; gives it, with all it holds, when it is a layer.
    fn read_line(
        &mut self,
        node: Node,
        around: &Chain,
        level: Option<Level>,
    ) -> Result<Option<Layer>, Refusal> {
        let word = Word::of(node.word());
        match word {
            Some(Word::Model) => {
                return Err(node.refuse(
                    "`model` is not said here since 0.1.4, as `search` has its own: remove it",
                ));
            }
            Some(word) if !around.names().is_empty() && !word.said_inside() => {
                return Err(node.refuse(format!("`{}` belongs outside every layer", word.as_str())));
            }
            Some(Word::Layer) => {
                let layer = Layer::read(node, level)?;
                // The layer has read its `describe`.
                let inner: Vec<Node> =
                    node.inside().into_iter().filter(|inner| inner.word() != "describe").collect();
                let inner = self.read_lines(&inner, &around.plus(layer.name()), layer.level())?;
                return Ok(Some(layer.holding(inner)));
            }
            Some(Word::Language) => {
                add_new(&mut self.languages, Language::read(node)?, Language::location, node)?;
            }
            Some(Word::Architect) => {
                add_new(&mut self.architects, Architect::read(node)?, Architect::location, node)?;
            }
            Some(Word::Rule) => self.rules.add(Rule::read(node)?)?,
            Some(Word::Ignore) => self.ignores.push(Ignore::read(node)?),
            Some(Word::Tests) => self.tests.push(Tests::read(node)?),
            // At the top, `describe` is a check, of a rule nobody declares.
            Some(Word::Describe) | None => self.checks.add(Check::read(node, around)?),
        }
        Ok(None)
    }
}

/// Adds `one`, a language or an architect that `node` names, to `all`, where none is at its location yet.
fn add_new<T>(
    all: &mut Vec<T>,
    one: T,
    location: fn(&T) -> &Location,
    node: Node,
) -> Result<(), Refusal> {
    if all.iter().any(|known| location(known) == location(&one)) {
        return Err(node.refuse(format!("{} `{}` is given twice", node.word(), location(&one))));
    }
    all.push(one);
    Ok(())
}

/// A spec is read from its text.
impl FromStr for Draft {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let document = Document::read(text)?;
        let mut draft = Self::default();
        draft.layers = draft.read_lines(&document.nodes(), &Chain::default(), None)?;
        Ok(draft)
    }
}
