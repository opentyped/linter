//! A spec as `linter fmt` writes it: the same spec, in the one form it has. What says the same is in one
//! place, the most general first: languages, rules, what is left out, the checks of everything, then the
//! layers. Comments stay with what they are written above, and a line between two things stays one.

use anyhow::Result;
use kdl::{KdlDocument, KdlEntry, KdlNode};

use crate::{document::Document, spec::Spec};

/// How wide a block written in one line may be, to stay one.
const WIDE: usize = 120;

/// What is written four spaces further in for each block it is in.
const INDENT: &str = "    ";

impl Spec {
    /// `text` in the form it has.
    ///
    /// # Errors
    ///
    /// When it is no KDL.
    pub fn format(text: &str) -> Result<String> {
        let read = Document::read(text)?;
        let document = read.kdl();
        let mut nodes: Vec<&KdlNode> = document.nodes().iter().collect();
        let first = nodes.first().map(|node| leading(node)).unwrap_or_default();
        // What is above the first, and apart from it, is about all of it: it stays at the top.
        let (head, own) = first.rsplit_once("\n\n").map_or(("", first), |(head, own)| (head, own));
        let mut out = String::new();
        between_into(&mut out, &format!("{head}\n\n"), 0);
        let first = nodes.first().map(|node| std::ptr::from_ref(*node));
        nodes.sort_by_key(|node| place(node.name().value()));
        let mut last = None;
        for node in nodes {
            let here = place(node.name().value());
            let above = if first == Some(std::ptr::from_ref(node)) { own } else { leading(node) };
            // A section is apart from the one before it, and the comments above its first line go with that line.
            if last.is_some_and(|last| last != here) {
                gap(&mut out);
            }
            node_into(&mut out, node, above, 0);
            last = Some(here);
        }
        let end = document.format().map(|it| it.trailing.as_str()).unwrap_or_default();
        between_into(&mut out, end, 0);
        // A file ends in one line break, and not in a line between.
        Ok(format!("{}\n", out.trim_end()))
    }
}

/// Where what is called `name` is, of a spec's parts.
fn place(name: &str) -> u8 {
    match name {
        "language" | "model" => 0,
        "rule" | "architect" => 1,
        "tests" | "ignore" => 2,
        "layer" => 4,
        _ => 3,
    }
}

/// What is written above `node`: lines between, and comments.
fn leading(node: &KdlNode) -> &str {
    node.format().map(|it| it.leading.as_str()).unwrap_or_default()
}

/// Adds `node`, `depth` blocks in, with what is `above` it.
fn node_into(out: &mut String, node: &KdlNode, above: &str, depth: usize) {
    between_into(out, above, depth);
    let line = line(node);
    let indent = INDENT.repeat(depth);
    out.push_str(&wrapped(&words(node), &indent));
    if let Some(children) = node.children() {
        match inline(children).filter(|it| indent.len() + line.len() + it.len() + 4 <= WIDE) {
            Some(inner) => {
                out.extend([" { ", &inner, " }"]);
            }
            None if children.nodes().is_empty() => out.push_str(" {}"),
            None => {
                out.push_str(" {\n");
                for child in children.nodes() {
                    node_into(out, child, leading(child), depth + 1);
                }
                let end = children.format().map(|it| it.trailing.as_str()).unwrap_or_default();
                between_into(out, end, depth + 1);
                // A block ends where its last line is.
                while out.ends_with("\n\n") {
                    out.pop();
                }
                out.extend([indent.as_str(), "}"]);
            }
        }
    }
    // A comment at the end of its line is what ends the node, as a line break is.
    let end = node.format().map(|it| it.terminator.as_str()).unwrap_or_default();
    let after = end.split('\n').next().unwrap_or_default().trim();
    if after.starts_with("//") {
        out.extend([" ", after]);
    }
    out.push('\n');
}

/// `node` without what is in it, in words: its name, and each of its entries as it is written.
fn words(node: &KdlNode) -> Vec<String> {
    let entries = node.entries().iter().map(entry_text);
    std::iter::once(node.name().to_string()).chain(entries).collect()
}

/// `node` without what is in it, in one line.
fn line(node: &KdlNode) -> String {
    words(node).join(" ")
}

/// The `words` of a node, `indent` in, in lines no wider than there is room for: what goes on is a level
/// further in, after a `\`. A word is never broken.
fn wrapped(words: &[String], indent: &str) -> String {
    let mut out = indent.to_owned();
    let mut width = indent.len();
    for (at, word) in words.iter().enumerate() {
        if at > 0 && width + 1 + word.len() + 2 > WIDE {
            out.extend([" \\\n", indent, INDENT]);
            width = indent.len() + INDENT.len();
        } else if at > 0 {
            out.push(' ');
            width += 1;
        }
        out.push_str(word);
        width += word.len();
    }
    out
}

fn entry_text(entry: &KdlEntry) -> String {
    let value =
        entry.format().map_or_else(|| entry.value().to_string(), |it| it.value_repr.clone());
    entry.name().map_or_else(|| value.clone(), |name| format!("{name}={value}"))
}

/// What is in `children` in one line, when it was written so and has no comment.
fn inline(children: &KdlDocument) -> Option<String> {
    let format = children.format();
    let written =
        format.is_some_and(|it| !it.leading.contains('\n') && !it.trailing.contains('\n'));
    let nodes = children.nodes();
    let plain = nodes.iter().all(|node| {
        let leading = node.format().map(|it| it.leading.as_str()).unwrap_or_default();
        !leading.contains('\n')
            && !leading.contains("//")
            && node.children().is_none_or(|it| inline(it).is_some())
    });
    if !written || !plain || nodes.is_empty() {
        return None;
    }
    let each = nodes.iter().map(|node| match node.children().and_then(inline) {
        Some(inner) => format!("{} {{ {inner} }}", line(node)),
        None => line(node),
    });
    Some(each.collect::<Vec<_>>().join("; "))
}

/// Adds the comments in `text`, which is between two things, `depth` blocks in. A line between stays, as one,
/// but at the start of a block.
fn between_into(out: &mut String, text: &str, depth: usize) {
    let indent = INDENT.repeat(depth);
    let mut lines: Vec<&str> = text.split('\n').map(str::trim).collect();
    // What is after the last line break is no line: the indentation of what comes next.
    lines.pop();
    let mut blank = false;
    for line in lines {
        if line.is_empty() {
            blank = true;
            continue;
        }
        if blank {
            gap(out);
        }
        blank = false;
        out.extend([indent.as_str(), line, "\n"]);
    }
    if blank {
        gap(out);
    }
}

/// A line between what is written and what comes next: one, and none at the start of all or of a block.
fn gap(out: &mut String) {
    if !out.is_empty() && !out.ends_with("\n\n") && !out.ends_with("{\n") {
        out.push('\n');
    }
}
