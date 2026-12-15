use std::collections::BTreeSet;

use anyhow::{Context as _, Result, bail};
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};

use crate::view::{Problem, View};

const HEAD: &str = "// What `linter view` saw. `linter check` tells what is new since.\n";

impl View {
    /// Reads the text of an `arch.view`.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        let document = KdlDocument::parse(text).context("arch.view does not read")?;
        let mut view = Self::default();
        for part in document.nodes() {
            for node in part.iter_children() {
                let mut words = words(node).into_iter();
                let first = words.next().context("arch.view: a line names nothing")?;
                match part.name().value() {
                    "problems" => view.problems.push(Problem {
                        rule: node.name().value().to_owned(),
                        path: first,
                        message: words.next().context("arch.view: a problem says nothing")?,
                    }),
                    "layers" => drop(view.layers.insert(first, words.collect::<BTreeSet<_>>())),
                    other => bail!("arch.view has no `{other}`"),
                }
            }
        }
        Ok(view)
    }

    /// Its text: the same for the same view.
    #[must_use]
    pub fn text(&self) -> String {
        let problems = self.problems.iter().map(|one| line(&one.rule, &[&one.path, &one.message]));
        let layers = self.layers.iter().map(|(name, uses)| {
            line(
                "layer",
                &std::iter::once(name).chain(uses).map(String::as_str).collect::<Vec<_>>(),
            )
        });
        let mut text = HEAD.to_owned();
        let parts: [(&str, String); 2] =
            [("problems", problems.collect()), ("layers", layers.collect())];
        for (name, inside) in parts {
            text.extend(["\n", name, " {\n", &inside, "}\n"]);
        }
        text
    }
}

fn line(name: &str, words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|word| quoted(word)).collect();
    format!("    {name} {}\n", words.join(" "))
}

fn quoted(text: &str) -> String {
    let escape = |letter: char| match letter {
        '"' => "\\\"".to_owned(),
        '\\' => "\\\\".to_owned(),
        '\n' => "\\n".to_owned(),
        '\t' => "\\t".to_owned(),
        '\r' => "\\r".to_owned(),
        letter if letter.is_control() => format!("\\u{{{:x}}}", u32::from(letter)),
        letter => letter.to_string(),
    };
    format!("\"{}\"", text.chars().map(escape).collect::<String>())
}

fn words(node: &KdlNode) -> Vec<String> {
    let text = node.entries().iter().map(KdlEntry::value);
    text.filter_map(KdlValue::as_string).map(str::to_owned).collect()
}
