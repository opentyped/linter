use anyhow::{Context as _, Error, Result, bail, ensure};
use config::{Config, Level};
use kdl::{KdlDocument, KdlNode};

use crate::{
    description::Description,
    layer::Layer,
    line::Line,
    name::Name,
    node,
    patterns::Patterns,
    spec::{Check, Paths, Rule, Spec, Spoken},
};

/// The spec's own nodes that are not about a layer.
const OUTSIDE: [&str; 6] = ["language", "model", "architect", "rule", "ignore", "tests"];

/// What says in a layer how general that is, and what it is for.
const DESCRIBE: &str = "describe";

impl Spec {
    /// Reads `text`.
    ///
    /// # Errors
    ///
    /// When it is not KDL, or says something a spec cannot; the line is in the message.
    pub fn parse(text: &str) -> Result<Self> {
        let spec = Self::draft(text)?;
        if let Some(check) = spec.lacking().next() {
            let (name, line) = (&check.config.name, check.line);
            bail!(
                "arch.spec:{line}: no `rule \"{name}\" \"<url>\"` is declared: linter add {name}"
            );
        }
        Ok(spec)
    }

    /// Reads `text`, which may use rules it does not name yet.
    ///
    /// # Errors
    ///
    /// As [`Self::parse`] otherwise.
    pub fn draft(text: &str) -> Result<Self> {
        let document = document(text)?;
        let mut reader = Reader { text, spec: Self::default(), around: Vec::new(), level: None };
        reader.spec.layers = reader.nodes(document.nodes())?;
        Ok(reader.spec)
    }

    /// The checks of rules it does not name.
    pub fn lacking(&self) -> impl Iterator<Item = &Check> {
        let known = |check: &Check| self.rules.iter().any(|rule| rule.name == check.config.name);
        self.checks.iter().filter(move |check| !known(check))
    }
}

/// `text` as KDL; the line of what is not is in the message.
pub(crate) fn document(text: &str) -> Result<KdlDocument> {
    KdlDocument::parse(text).map_err(|error| {
        let problem = error.diagnostics.first();
        let line = Line::at(text, problem.map_or(0, |problem| problem.span.offset()));
        let what = problem.map_or_else(|| error.to_string(), ToString::to_string);
        anyhow::anyhow!("arch.spec:{line}: {what}")
    })
}

struct Reader<'a> {
    text: &'a str,
    spec: Spec,
    /// The layers being read, outermost first.
    around: Vec<String>,
    /// How general the innermost of them that says so is.
    level: Option<Level>,
}

impl Reader<'_> {
    /// Reads `nodes`; the layers among them.
    fn nodes(&mut self, nodes: &[KdlNode]) -> Result<Vec<Layer>> {
        let mut layers: Vec<Layer> = Vec::new();
        for node in nodes {
            let at = Line::at(self.text, node.span().offset());
            let layer = self.node(node, at).with_context(|| format!("arch.spec:{at}"))?;
            let Some(layer) = layer else { continue };
            let twice = layers.iter().any(|known| known.name() == layer.name());
            ensure!(!twice, "arch.spec:{at}: layer `{}` is defined twice", layer.name());
            layers.push(layer);
        }
        Ok(layers)
    }

    fn node(&mut self, node: &KdlNode, line: Line) -> Result<Option<Layer>> {
        let name = node.name().value();
        ensure!(
            self.around.is_empty() || !OUTSIDE.contains(&name),
            "`{name}` belongs outside every layer"
        );
        // What is inside a layer is read one by one, for its lines; an `except` of a check is
        // not the rule's to know.
        let outside = OUTSIDE.contains(&name);
        let config =
            node::config(node, &|inside| name != "layer" && (outside || inside != "except"))?;
        match name {
            "layer" => {
                let names = config.words().map_err(Error::msg)?;
                config.spent().map_err(Error::msg)?;
                return self.layer(node, names).map(Some);
            }
            "language" | "architect" => self.named(name, &config, line)?,
            "model" => {
                bail!("`model` is not said here since 0.1.4, as `search` has its own: remove it")
            }
            "rule" => {
                let rule = rule(&config, line).map_err(Error::msg)?;
                let twice = self.spec.rules.iter().any(|known| known.name == rule.name);
                ensure!(!twice, "rule `{}` is declared twice", rule.name);
                self.spec.rules.push(rule);
            }
            "ignore" => self.spec.ignore.push(excused(&config, line)?),
            "tests" => {
                let patterns = Patterns::read_all(&config.words().map_err(Error::msg)?)?;
                self.spec.tests.push(Paths { patterns, line });
            }
            _ => {
                let check = self.check(node, config, line)?;
                self.spec.checks.push(check);
                return Ok(None);
            }
        }
        config.spent().map_err(Error::msg)?;
        Ok(None)
    }

    /// A file that the node called `word` names.
    fn named(&mut self, word: &str, config: &Config, line: Line) -> Result<()> {
        let path = config.word().map_err(Error::msg)?;
        let spec = &mut self.spec;
        let known = match word {
            "language" => &mut spec.languages,
            _ => &mut spec.architects,
        };
        ensure!(!known.iter().any(|one| one.path == path), "{word} `{path}` is given twice");
        known.push(Spoken { path, line });
        Ok(())
    }

    fn check(&self, node: &KdlNode, config: Config, line: Line) -> Result<Check> {
        let excepts = node.iter_children().filter(|child| child.name().value() == "except");
        let excepts = excepts.map(|child| {
            let line = Line::at(self.text, child.span().offset());
            let config = node::config(child, &|_| true);
            let paths = config.and_then(|config| excused(&config, line));
            paths.with_context(|| format!("line {line}"))
        });
        let except = excepts.collect::<Result<_>>()?;
        let span = node.span();
        let text = self.text.get(span.offset()..span.offset() + span.len());
        let text = text.unwrap_or_default().trim().to_owned();
        Ok(Check { config, layers: self.around.clone(), line, text, except })
    }

    fn layer(&mut self, node: &KdlNode, mut names: Vec<String>) -> Result<Layer> {
        ensure!(names.len() > 1, "layer \"<name>\" \"<path>\"…");
        let name = names.remove(0);
        let inside = node.children().map_or(&[][..], KdlDocument::nodes);
        let (said, inside): (Vec<KdlNode>, Vec<KdlNode>) =
            inside.iter().cloned().partition(|node| node.name().value() == DESCRIBE);
        ensure!(said.len() < 2, "`{name}` is described twice");
        let description = said.first().map(Description::read).transpose()?;
        let line = Line::at(self.text, node.span().offset());
        let layer = Layer::new(
            Name::from(&*name),
            description,
            self.level,
            Patterns::read_all(&names)?,
            line,
        );
        let around = std::mem::replace(&mut self.level, layer.level());
        self.around.push(name);
        let layers = self.nodes(&inside);
        self.around.pop();
        self.level = around;
        Ok(layer.holding(layers?))
    }
}

fn rule(config: &Config, line: Line) -> config::Result<Rule> {
    let words = config.words()?.try_into().ok();
    let [name, module]: [String; 2] = words.ok_or("rule \"<name>\" \"<url>\"")?;
    if name == "layer" || name == DESCRIBE || OUTSIDE.contains(&name.as_str()) {
        return Err(format!("`{name}` is the spec's own word"));
    }
    let mut run = Vec::new();
    for child in config.children() {
        if child.name != "run" {
            return Err(format!("a rule may only be allowed to `run`, not `{}`", child.name));
        }
        let commands = child.words()?;
        if commands.is_empty() || commands.iter().any(|command| command.trim().is_empty()) {
            return Err("`run` takes the commands the rule may run".to_owned());
        }
        run.extend(commands);
    }
    Ok(Rule { name, module, run, line })
}

/// The paths of a node that lets them off. It has to say why; only who reviews the spec
/// reads it.
fn excused(config: &Config, line: Line) -> Result<Paths> {
    let words = config.words().map_err(Error::msg)?;
    let reason: String = config.prop("reason").map_err(Error::msg)?;
    ensure!(!reason.trim().is_empty(), "`{}` needs a reason", config.name);
    ensure!(!words.is_empty(), "`{}` names no path", config.name);
    config.spent().map_err(Error::msg)?;
    Ok(Paths { patterns: Patterns::read_all(&words)?, line })
}

#[cfg(test)]
mod tests {
    use crate::{Description, Layer, Level, Spec};

    fn error(text: &str) -> String {
        format!("{:#}", Spec::parse(text).err().unwrap_or_else(|| anyhow::anyhow!("accepted")))
    }

    #[test]
    fn mistakes_name_their_line() {
        assert!(error("\nnames case=\"snake\"").starts_with("arch.spec:2: no `rule \"names\""));
        assert!(error("layer \"a\"").starts_with("arch.spec:1"));
        assert!(error("rule \"x\" \"x.wasm\"\nx { except \"a.rs\" }").contains("reason"));
        assert!(error("tests \"a\" { except \"b\" reason=\"c\" }").contains("nothing inside"));
        assert!(error("rule \"x\" \"x.wasm\" { write \"a\" }").contains("may only be allowed"));
        assert!(error("layer \"a\" \"a\" {\n language \"x\"\n}").contains("outside every layer"));
        assert!(error("layer \"a\" {").starts_with("arch.spec:1"));
        assert!(error("rule \"x\" \"x.wasm\" { run \" \" }").contains("the commands"));
    }

    #[test]
    fn checks_know_their_layers() -> anyhow::Result<()> {
        let text = "rule \"r\" \"r.wasm\"\nlayer \"a\" \"a\" {\n layer \"b\" \"b\" {\n  r 1 x=#true { y }\n }\n}";
        let spec = Spec::parse(text)?;
        let check = &spec.checks[0];
        assert_eq!(
            (check.layers.as_slice(), check.line.number()),
            (&["a".into(), "b".into()][..], 4)
        );
        assert_eq!(check.config.children()[0].name, "y");
        let described = |inside: &str| format!("layer \"a\" \"a\" {{ {inside} }}");
        for wrong in ["describe", "describe \" \"", "describe std", "describe a b \"c\""] {
            assert!(error(&described(wrong)).contains("what it is for"), "{wrong}");
        }
        assert!(error(&described("describe core \"a\"")).contains("std, external, domain"));
        assert!(error(&described("describe \"a\"; describe \"b\"")).contains("twice"));
        let spec = Spec::parse(&described("describe domain \"what it is about\""))?;
        let layer = spec.layers().into_iter().next();
        assert_eq!(
            layer.and_then(Layer::description).map(Description::what),
            Some("what it is about")
        );
        assert_eq!(layer.and_then(Layer::level), Some(Level::Domain));
        Ok(())
    }
}
