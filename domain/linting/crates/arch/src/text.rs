use anyhow::{Context as _, Result, bail};
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};

use crate::accepted::{Accepted, Problem};

const HEAD: &str = "// Problems that were accepted. `linter check` tells what is new since.\n";

impl Accepted {
    /// Reads the text of an `arch.accepted`.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        let document = KdlDocument::parse(text).context("arch.accepted does not read")?;
        let mut accepted = Self::default();
        for part in document.nodes() {
            for node in part.iter_children() {
                let mut words = words(node).into_iter();
                let first = words.next().context("arch.accepted: a line names nothing")?;
                match part.name().value() {
                    "problems" => accepted.problems.push(Problem {
                        rule: node.name().value().to_owned(),
                        path: first,
                        message: words.next().context("arch.accepted: a problem says nothing")?,
                    }),
                    // What each layer used, as it was kept up to 0.1.3: that is for the spec to say.
                    "layers" => {}
                    other => bail!("arch.accepted has no `{other}`"),
                }
            }
        }
        Ok(accepted)
    }

    /// Its text: the same for the same accepted.
    #[must_use]
    pub fn text(&self) -> String {
        let problems = self.problems.iter().map(|one| line(&one.rule, &[&one.path, &one.message]));
        format!("{HEAD}\nproblems {{\n{}}}\n", problems.collect::<String>())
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
