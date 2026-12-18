//! A spec as `linter fmt` writes it: the same spec, in the one form it has. What says the same is in one
//! place, the most general first: languages, rules, what is left out, the checks of everything, then the
//! layers. Comments stay with what they are written above, and a line between two things stays one.

use kdl::{KdlDocument, KdlEntry, KdlNode};

use crate::{document::Document, refusal::Refusal, section::Section, word::Word};

/// How wide a block written in one line may be, to stay one.
const WIDE: usize = 120;

/// What is written four spaces further in for each block it is in.
const INDENT: &str = "    ";

/// `text`, a spec, in the one form it has. It needs only KDL: one that does not read yet has one too.
///
/// # Errors
///
/// When it is no KDL.
pub fn format(text: &str) -> Result<String, Refusal> {
    let document = Document::read(text)?;
    let document = document.kdl();
    let first = document.nodes().first().map(leading).unwrap_or_default();
    // What is above the first line, and apart from it, is about all of it: it stays at the top.
    let (header, own) = first.rsplit_once("\n\n").unwrap_or(("", first));
    let mut form = Form::default();
    form.comments(&format!("{header}\n\n"), 0);
    // What is no word of the spec's own is a check.
    let section =
        |node: &KdlNode| Word::of(node.name().value()).map_or(Section::Checks, Word::section);
    let mut nodes: Vec<(usize, Section, &KdlNode)> =
        document.nodes().iter().enumerate().map(|(at, node)| (at, section(node), node)).collect();
    nodes.sort_by_key(|(_, section, _)| *section);
    let mut last = None;
    for (at, section, node) in nodes {
        // A section is apart from the one before it, and the comments above its first line go with that line.
        if last.is_some_and(|last| last != section) {
            form.gap();
        }
        form.line(node, if at == 0 { own } else { leading(node) }, 0);
        last = Some(section);
    }
    form.comments(document.format().map(|it| it.trailing.as_str()).unwrap_or_default(), 0);
    Ok(form.text())
}

/// A spec as it is written in its one form, so far.
#[derive(Default)]
struct Form(String);

impl Form {
    /// Adds `node`, `depth` blocks in, with what is `above` it.
    fn line(&mut self, node: &KdlNode, above: &str, depth: usize) {
        self.comments(above, depth);
        let line = words(node).join(" ");
        let indent = INDENT.repeat(depth);
        self.0.push_str(&wrapped(&words(node), &indent));
        if let Some(children) = node.children() {
            match inline(children).filter(|it| indent.len() + line.len() + it.len() + 4 <= WIDE) {
                Some(inner) => self.0.extend([" { ", &inner, " }"]),
                None if children.nodes().is_empty() => self.0.push_str(" {}"),
                None => self.block(children, depth),
            }
        }
        // A comment at the end of its line is what ends the node, as a line break is.
        let end = node.format().map(|it| it.terminator.as_str()).unwrap_or_default();
        let after = end.split('\n').next().unwrap_or_default().trim();
        if after.starts_with("//") {
            self.0.extend([" ", after]);
        }
        self.0.push('\n');
    }

    /// Adds `children`, the lines inside a line `depth` blocks in, each on its own line, in braces.
    fn block(&mut self, children: &KdlDocument, depth: usize) {
        self.0.push_str(" {\n");
        for child in children.nodes() {
            self.line(child, leading(child), depth + 1);
        }
        self.comments(
            children.format().map(|it| it.trailing.as_str()).unwrap_or_default(),
            depth + 1,
        );
        // A block ends where its last line is.
        while self.0.ends_with("\n\n") {
            self.0.pop();
        }
        self.0.extend([INDENT.repeat(depth).as_str(), "}"]);
    }

    /// Adds the comments in `text`, which is between two lines, `depth` blocks in. A line between stays, as one,
    /// but at the start of a block.
    fn comments(&mut self, text: &str, depth: usize) {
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
                self.gap();
            }
            blank = false;
            self.0.extend([indent.as_str(), line, "\n"]);
        }
        if blank {
            self.gap();
        }
    }

    /// A line between what is written and what comes next: one, and none at the start of all or of a block.
    fn gap(&mut self) {
        if !self.0.is_empty() && !self.0.ends_with("\n\n") && !self.0.ends_with("{\n") {
            self.0.push('\n');
        }
    }

    /// What is written, ending in one line break, and not in a line between.
    fn text(self) -> String {
        format!("{}\n", self.0.trim_end())
    }
}

/// What is written above `node`: lines between, and comments.
fn leading(node: &KdlNode) -> &str {
    node.format().map(|it| it.leading.as_str()).unwrap_or_default()
}

/// `node` without what is in it, in words: its name, and each of its entries as it is written.
fn words(node: &KdlNode) -> Vec<String> {
    let entries = node.entries().iter().map(entry_text);
    std::iter::once(node.name().to_string()).chain(entries).collect()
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
        Some(inner) => format!("{} {{ {inner} }}", words(node).join(" ")),
        None => words(node).join(" "),
    });
    Some(each.collect::<Vec<_>>().join("; "))
}
