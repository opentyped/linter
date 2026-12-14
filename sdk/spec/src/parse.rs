use anyhow::{Context as _, Error, Result, ensure};
use contract::Config;
use globset::{GlobBuilder, GlobMatcher};
use kdl::{KdlDocument, KdlNode};
use serde::Deserialize;

use crate::{
    layer::Layer,
    node,
    spec::{Check, Paths, Rule, Spec},
};

/// The spec's own nodes that are not about a layer.
const OUTSIDE: [&str; 4] = ["language", "rule", "ignore", "tests"];

impl Spec {
    /// Reads `text`.
    ///
    /// # Errors
    ///
    /// When it is not KDL, or says something a spec cannot; the line is in the message.
    pub fn parse(text: &str) -> Result<Self> {
        let document = KdlDocument::parse(text).map_err(|error| {
            let problem = error.diagnostics.first();
            let line = problem.map_or(1, |problem| line(text, problem.span.offset()));
            let what = problem.map_or_else(|| error.to_string(), ToString::to_string);
            anyhow::anyhow!("arch.spec:{line}: {what}")
        })?;
        let mut reader = Reader { text, spec: Spec::default(), around: Vec::new() };
        reader.spec.layers = reader.nodes(document.nodes())?;
        reader.finish()
    }
}

struct Reader<'a> {
    text: &'a str,
    spec: Spec,
    /// The layers being read, outermost first.
    around: Vec<String>,
}

impl Reader<'_> {
    /// Reads `nodes`; the layers among them.
    fn nodes(&mut self, nodes: &[KdlNode]) -> Result<Vec<Layer>> {
        let mut layers: Vec<Layer> = Vec::new();
        for node in nodes {
            let at = line_of(self.text, node);
            let layer = self.node(node, at).with_context(|| format!("arch.spec:{at}"))?;
            let Some(layer) = layer else { continue };
            let twice = layers.iter().any(|known| known.name == layer.name);
            ensure!(!twice, "arch.spec:{at}: layer `{}` is defined twice", layer.name);
            layers.push(layer);
        }
        Ok(layers)
    }

    fn node(&mut self, node: &KdlNode, line: usize) -> Result<Option<Layer>> {
        let name = node.name().value();
        ensure!(
            self.around.is_empty() || !OUTSIDE.contains(&name),
            "`{name}` belongs outside every layer"
        );
        // What is inside a layer is read one by one, for its lines; an `except` of a check is
        // not the rule's to know.
        let outside = OUTSIDE.contains(&name);
        let config =
            node::config(node, &|inside| name != "layer" && (outside || inside != "except"));
        match name {
            "layer" => {
                let names = config.words().map_err(Error::msg)?;
                config.spent().map_err(Error::msg)?;
                return self.layer(node, names).map(Some);
            }
            "language" => self.spec.languages.push(config.word().map_err(Error::msg)?),
            "rule" => {
                let rule = rule(&config).map_err(Error::msg)?;
                let twice = self.spec.rules.iter().any(|known| known.name == rule.name);
                ensure!(!twice, "rule `{}` is declared twice", rule.name);
                self.spec.rules.push(rule);
            }
            "ignore" => self.spec.ignore.push(excused(&config, line)?),
            "tests" => {
                let globs = globs(&config.words().map_err(Error::msg)?)?;
                self.spec.tests.push(Paths { globs, line });
            }
            _ => {
                let excepts = node.iter_children().filter(|child| child.name().value() == "except");
                let excepts = excepts.map(|child| {
                    let line = line_of(self.text, child);
                    excused(&node::config(child, &|_| true), line)
                        .with_context(|| format!("line {line}"))
                });
                let (layers, except) = (self.around.clone(), excepts.collect::<Result<_>>()?);
                self.spec.checks.push(Check { config, layers, line, except });
                return Ok(None);
            }
        }
        config.spent().map_err(Error::msg)?;
        Ok(None)
    }

    fn layer(&mut self, node: &KdlNode, mut names: Vec<String>) -> Result<Layer> {
        ensure!(names.len() > 1, "layer \"<name>\" \"<path>\"…");
        let name = names.remove(0);
        self.around.push(name.clone());
        let layers = self.nodes(node.children().map_or(&[][..], KdlDocument::nodes));
        self.around.pop();
        Ok(Layer { name, paths: globs(&names)?, layers: layers? })
    }

    /// The spec, once every rule it uses is known to exist.
    fn finish(self) -> Result<Spec> {
        for check in &self.spec.checks {
            let (name, line) = (&check.config.name, check.line);
            let known = self.spec.rules.iter().any(|rule| rule.name == *name);
            ensure!(known, "arch.spec:{line}: no `rule \"{name}\" \"<url>\"` is declared");
        }
        Ok(self.spec)
    }
}

fn rule(config: &Config) -> contract::Result<Rule> {
    let words = config.words()?.try_into().ok();
    let [name, module]: [String; 2] = words.ok_or("rule \"<name>\" \"<url>\"")?;
    if name == "layer" || OUTSIDE.contains(&name.as_str()) {
        return Err(format!("`{name}` is the spec's own word"));
    }
    let mut run = Vec::new();
    for child in config.children() {
        if child.name != "run" {
            return Err(format!("a rule may only be allowed to `run`, not `{}`", child.name));
        }
        run.extend(child.words()?);
    }
    Ok(Rule { name, module, run })
}

/// The paths of a node that lets them off. It has to say why; only who reviews the spec
/// reads it.
fn excused(config: &Config, line: usize) -> Result<Paths> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Props {
        reason: String,
    }
    let words = config.words().map_err(Error::msg)?;
    let Props { reason } = config.props().map_err(Error::msg)?;
    ensure!(!reason.trim().is_empty(), "`{}` needs a reason", config.name);
    ensure!(!words.is_empty(), "`{}` names no path", config.name);
    config.spent().map_err(Error::msg)?;
    Ok(Paths { globs: globs(&words)?, line })
}

fn globs(paths: &[String]) -> Result<Vec<GlobMatcher>> {
    let build = |path: &String| {
        let glob = GlobBuilder::new(path).literal_separator(true).build();
        Ok(glob.with_context(|| format!("`{path}` is not a path pattern"))?.compile_matcher())
    };
    paths.iter().map(build).collect()
}

fn line_of(text: &str, node: &KdlNode) -> usize {
    line(text, node.span().offset())
}

/// The line `offset` is on, from 1.
fn line(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())].split(|byte| *byte == b'\n').count()
}

#[cfg(test)]
mod tests {
    use crate::Spec;

    fn error(text: &str) -> String {
        format!("{:#}", Spec::parse(text).err().expect("refused"))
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
    }

    #[test]
    fn checks_know_their_layers() {
        let text = "rule \"r\" \"r.wasm\"\nlayer \"a\" \"a\" {\n layer \"b\" \"b\" {\n  r 1 x=#true { y }\n }\n}";
        let spec = Spec::parse(text).unwrap();
        let check = &spec.checks[0];
        assert_eq!((check.layers.as_slice(), check.line), (&["a".into(), "b".into()][..], 4));
        assert_eq!(check.config.children()[0].name, "y");
    }
}
