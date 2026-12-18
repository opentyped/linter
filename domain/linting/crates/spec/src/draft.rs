use std::str::FromStr;

use config::Level;

use crate::{
    chain::Chain, check::Check, document::Document, ignore::Ignore, layer::Layer, layers::Layers,
    module::Module, node::Node, refusal::Refusal, rule::Rule, rules::Rules, source::Source,
    tests::Tests, word::Word,
};

/// A spec as read, whose checks may still call rules it does not declare.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    languages: Vec<Source>,
    architects: Vec<Source>,
    rules: Rules,
    layers: Vec<Layer>,
    checks: Vec<Check>,
    ignores: Vec<Ignore>,
    tests: Vec<Tests>,
}

impl Draft {
    /// The languages, in the order written.
    #[must_use]
    pub fn languages(&self) -> &[Source] {
        &self.languages
    }

    /// The architects of the repository's own, in the order written.
    #[must_use]
    pub fn architects(&self) -> &[Source] {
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
    pub fn checks(&self) -> &[Check] {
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
        let languages = self.languages.iter().map(|language| Module::Language(language.as_str()));
        languages.chain(rules)
    }

    /// The checks whose rule it does not declare.
    pub fn undeclared(&self) -> impl Iterator<Item = &Check> {
        self.checks.iter().filter(|check| !self.rules.contains(check.rule()))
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
            Some(Word::Language) => add_source(&mut self.languages, node)?,
            Some(Word::Architect) => add_source(&mut self.architects, node)?,
            Some(Word::Rule) => self.rules.add(Rule::read(node)?)?,
            Some(Word::Ignore) => self.ignores.push(Ignore::read(node)?),
            Some(Word::Tests) => self.tests.push(Tests::read(node)?),
            // At the top, `describe` is a check, of a rule nobody declares.
            Some(Word::Describe) | None => self.checks.push(Check::read(node, around)?),
        }
        Ok(None)
    }
}

/// Adds the source that `node`, a `language` or `architect` line, names to `all`, where it is not yet.
fn add_source(all: &mut Vec<Source>, node: Node) -> Result<(), Refusal> {
    let source = Source::read(node)?;
    if all.iter().any(|known| known.as_str() == source.as_str()) {
        return Err(node.refuse(format!("{} `{source}` is given twice", node.word())));
    }
    all.push(source);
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
