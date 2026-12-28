//! A spec as `stopslop fmt` writes it: the same spec, in the one form it has. What says the same is in one
//! place, the most general first: languages, rules, what is left out, the checks of everything, then the
//! layers. Comments stay with what they are written above, and a line between two things stays one.

use kdl::{KdlDocument, KdlEntry, KdlNode};

use crate::{document::Document, keyword::Keyword, mistake::Mistake, section::Section};

/// How wide a block written in one line may be, to stay one.
const WIDE: usize = 120;

/// What is written four spaces further in for each block it is in.
const INDENT: &str = "    ";

/// `text`, a spec, in the one form it has. It needs only KDL: one that does not read yet has one too.
///
/// # Errors
///
/// When it is no KDL.
pub fn format(text: &str) -> Result<String, Mistake> {
    let document = Document::read(text)?;
    let nodes: Vec<&KdlNode> = document.nodes().into_iter().map(|node| node.kdl).collect();
    let first = nodes.first().copied().map(leading).unwrap_or_default();
    // What is above the first line, and apart from it, is about all of it: it stays at the top.
    let (header, own) = first.rsplit_once("\n\n").unwrap_or(("", first));
    // What starts with no keyword is a check.
    let section =
        |node: &KdlNode| node.name().value().parse().map_or(Section::Checks, Keyword::section);
    let mut nodes: Vec<(Section, &str, &KdlNode)> = (nodes.iter().enumerate())
        .map(|(at, node)| (section(node), if at == 0 { own } else { leading(node) }, *node))
        .collect();
    nodes.sort_by_key(|(section, ..)| *section);
    let mut form = Form::default();
    form.comments(&format!("{header}\n\n"), 0);
    for (at, (section, above, node)) in nodes.iter().enumerate() {
        // A section is apart from the one before it, and the comments above its first line go with that line.
        if at > 0 && nodes[at - 1].0 != *section {
            form.gap();
        }
        form.node(node, above, 0);
    }
    form.comments(document.footer(), 0);
    Ok(form.text())
}

/// A spec as it is written in its one form, so far.
#[derive(Default)]
struct Form {
    /// What is written.
    text: String,
    /// Whether a blank line is owed before the next line: one, and none at the start of all, right after `{`, before
    /// `}` or at the end.
    owed: bool,
}

impl Form {
    /// Adds `node`, `depth` blocks in, with what is `above` it.
    fn node(&mut self, node: &KdlNode, above: &str, depth: usize) {
        self.comments(above, depth);
        let (head, indent) = (words(node), INDENT.repeat(depth));
        self.start(&wrapped(&head, &indent));
        if let Some(children) = node.children() {
            let line = head.join(" ");
            let width =
                |inner: &str| indent.len() + line.len() + " { ".len() + inner.len() + " }".len();
            match inline(children).filter(|inner| width(inner) <= WIDE) {
                Some(inner) => self.text.extend([" { ", &inner, " }"]),
                None if children.nodes().is_empty() => self.text.push_str(" {}"),
                None => self.block(children, depth),
            }
        }
        // A comment at the end of its line is what ends the node, as a line break is.
        let end = node.format().map(|it| it.terminator.as_str()).unwrap_or_default();
        let after = end.split_once('\n').map_or(end, |(line, _)| line).trim();
        if after.starts_with("//") {
            self.text.extend([" ", after]);
        }
        self.text.push('\n');
    }

    /// Adds `children`, the lines inside a line `depth` blocks in, each on its own line, in braces.
    fn block(&mut self, children: &KdlDocument, depth: usize) {
        self.text.push_str(" {\n");
        for child in children.nodes() {
            self.node(child, leading(child), depth + 1);
        }
        let trailing = children.format().map(|it| it.trailing.as_str()).unwrap_or_default();
        self.comments(trailing, depth + 1);
        // A block ends where its last line is.
        self.owed = false;
        self.text.extend([INDENT.repeat(depth).as_str(), "}"]);
    }

    /// Adds the comments in `text`, which is between two lines, `depth` blocks in; a line between them is owed.
    fn comments(&mut self, text: &str, depth: usize) {
        let mut lines: Vec<&str> = text.split('\n').map(str::trim).collect();
        // What is after the last line break is no line: the indentation of what comes next.
        lines.pop();
        for line in lines {
            if line.is_empty() {
                self.gap();
            } else {
                self.start(&format!("{}{line}\n", INDENT.repeat(depth)));
            }
        }
    }

    /// Owes a line between what is written and what comes next.
    fn gap(&mut self) {
        self.owed = true;
    }

    /// Starts a line with `text`, after the line between that is owed, but at the start of all or of a block.
    fn start(&mut self, text: &str) {
        if self.owed && !self.text.is_empty() && !self.text.ends_with("{\n") {
            self.text.push('\n');
        }
        self.owed = false;
        self.text.push_str(text);
    }

    /// What is written, ending in one line break: what is owed at the end is not.
    fn text(self) -> String {
        if self.text.is_empty() { "\n".to_owned() } else { self.text }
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

/// `entry` as written: its value, after its name and `=` when it is a property.
fn entry_text(entry: &KdlEntry) -> String {
    let value =
        entry.format().map_or_else(|| entry.value().to_string(), |it| it.value_repr.clone());
    match entry.name() {
        Some(name) => format!("{name}={value}"),
        None => value,
    }
}

/// What is in `children` in one line, when it was written so and has no comment, nor has what is inside it.
fn inline(children: &KdlDocument) -> Option<String> {
    let format = children.format();
    let written =
        format.is_some_and(|it| !it.leading.contains('\n') && !it.trailing.contains('\n'));
    let nodes = children.nodes();
    if !written || nodes.is_empty() {
        return None;
    }
    let each = nodes.iter().map(|node| {
        let above = leading(node);
        if above.contains('\n') || above.contains("//") {
            return None;
        }
        let head = words(node).join(" ");
        match node.children() {
            Some(inner) => Some(format!("{head} {{ {} }}", inline(inner)?)),
            None => Some(head),
        }
    });
    Some(each.collect::<Option<Vec<_>>>()?.join("; "))
}
