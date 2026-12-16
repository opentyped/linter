use anyhow::{Context as _, Error, Result, bail, ensure};
use config::{Config, Level};
use globset::{GlobBuilder, GlobMatcher};
use kdl::{KdlDocument, KdlNode};

use crate::{
    layer::Layer,
    node,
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
        let mut reader = Reader { text, spec: Self::default(), around: Vec::new() };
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
        let line = problem.map_or(1, |problem| line(text, problem.span.offset()));
        let what = problem.map_or_else(|| error.to_string(), ToString::to_string);
        anyhow::anyhow!("arch.spec:{line}: {what}")
    })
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
            node::config(node, &|inside| name != "layer" && (outside || inside != "except"))?;
        match name {
            "layer" => {
                let names = config.words().map_err(Error::msg)?;
                config.spent().map_err(Error::msg)?;
                return self.layer(node, names).map(Some);
            }
            "language" | "architect" | "model" => self.named(name, &config, line)?,
            "rule" => {
                let rule = rule(&config, line).map_err(Error::msg)?;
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
                let check = self.check(node, config, line)?;
                self.spec.checks.push(check);
                return Ok(None);
            }
        }
        config.spent().map_err(Error::msg)?;
        Ok(None)
    }

    /// A file that the node called `word` names.
    fn named(&mut self, word: &str, config: &Config, line: usize) -> Result<()> {
        let path = config.word().map_err(Error::msg)?;
        let spec = &mut self.spec;
        let known = match word {
            "language" => &mut spec.languages,
            "architect" => &mut spec.architects,
            _ => {
                let before = spec.model.replace(Spoken { path, line });
                ensure!(before.is_none(), "there is a model already");
                return Ok(());
            }
        };
        ensure!(!known.iter().any(|one| one.path == path), "{word} `{path}` is given twice");
        known.push(Spoken { path, line });
        Ok(())
    }

    fn check(&self, node: &KdlNode, config: Config, line: usize) -> Result<Check> {
        let excepts = node.iter_children().filter(|child| child.name().value() == "except");
        let excepts = excepts.map(|child| {
            let line = line_of(self.text, child);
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
        let (level, description) = said.first().map(described).transpose()?.unzip();
        self.around.push(name.clone());
        let layers = self.nodes(&inside);
        self.around.pop();
        let line = line_of(self.text, node);
        Ok(Layer {
            name,
            description,
            level: level.flatten(),
            paths: globs(&names)?,
            layers: layers?,
            line,
        })
    }
}

/// How general `node` says a layer is, when it does, and what it is for.
fn described(node: &KdlNode) -> Result<(Option<Level>, String)> {
    let config = node::config(node, &|_| true)?;
    let mut words = config.words().map_err(Error::msg)?;
    config.spent().map_err(Error::msg)?;
    let said = words.pop().filter(|said| !said.trim().is_empty() && said.parse::<Level>().is_err());
    let said = said.with_context(|| format!("{DESCRIBE} <level> \"<what it is for>\""))?;
    ensure!(words.len() < 2, "`{DESCRIBE}` takes a level, and what it is for");
    let level = words.pop().map(|level| level.parse().map_err(Error::msg)).transpose()?;
    Ok((level, said))
}

fn rule(config: &Config, line: usize) -> config::Result<Rule> {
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
fn excused(config: &Config, line: usize) -> Result<Paths> {
    let words = config.words().map_err(Error::msg)?;
    let reason: String = config.prop("reason").map_err(Error::msg)?;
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
    use crate::{Level, Spec};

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
        assert_eq!((check.layers.as_slice(), check.line), (&["a".into(), "b".into()][..], 4));
        assert_eq!(check.config.children()[0].name, "y");
        let described = |inside: &str| format!("layer \"a\" \"a\" {{ {inside} }}");
        for wrong in ["describe", "describe \" \"", "describe std", "describe a b \"c\""] {
            assert!(error(&described(wrong)).contains("what it is for"), "{wrong}");
        }
        assert!(error(&described("describe core \"a\"")).contains("std, external, domain"));
        assert!(error(&described("describe \"a\"; describe \"b\"")).contains("twice"));
        let spec = Spec::parse(&described("describe domain \"what it is about\""))?;
        let layer = &spec.layers[0];
        assert_eq!(layer.description.as_deref(), Some("what it is about"));
        assert_eq!(layer.level, Some(Level::Domain));
        Ok(())
    }
}
