use std::{collections::BTreeSet, fmt::Write as _};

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
        read(text)
    }

    /// Its text: the same for the same view.
    #[must_use]
    pub fn text(&self) -> String {
        write(self)
    }
}

fn write(view: &View) -> String {
    let problems = view.problems.iter().map(|one| line(&one.rule, &[&one.path, &one.message]));
    let layers = view.layers.iter().map(|(name, uses)| {
        line("layer", &std::iter::once(name).chain(uses).map(String::as_str).collect::<Vec<_>>())
    });
    let clusters = view.clusters.iter().map(|(name, files)| {
        let files = files.iter().map(|file| format!("    {}", line("file", &[file])));
        format!("    cluster {} {{\n{}    }}\n", quoted(name), files.collect::<Vec<_>>().concat())
    });
    let mut text = HEAD.to_owned();
    let parts: [(&str, String); 3] = [
        ("problems", problems.collect()),
        ("layers", layers.collect()),
        ("clusters", clusters.collect()),
    ];
    for (name, inside) in parts {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "\n{name} {{\n{inside}}}\n");
    }
    text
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

fn read(text: &str) -> Result<View> {
    let document = KdlDocument::parse(text).context("arch.view does not read")?;
    let mut view = View::default();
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
                "clusters" => {
                    let files = node.iter_children().flat_map(self::words).collect();
                    view.clusters.insert(first, files);
                }
                other => bail!("arch.view has no `{other}`"),
            }
        }
    }
    Ok(view)
}

fn words(node: &KdlNode) -> Vec<String> {
    let text = node.entries().iter().map(KdlEntry::value);
    text.filter_map(KdlValue::as_string).map(str::to_owned).collect()
}
