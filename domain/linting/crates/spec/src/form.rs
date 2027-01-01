//! A spec as `stopslop fmt` writes it: the same spec, in the one form it has. What says the same is in one
//! place, the most general first: languages, rules, scopes, connections, the checks of everything, then the
//! layers. Comments stay with what they are written above, and a line between two things stays one.

use kdl::{KdlDocument, KdlEntry, KdlNode};

use crate::{document::Document, keyword::Keyword, mistake::Mistake, node::Node, section::Section};

/// How wide a block written in one line may be, to stay one.
const WIDE: usize = 120;

/// What is written four spaces further in for each block it is in.
const INDENT: &str = "    ";

/// Group and wrap a spec without resolving its rules. Leave typed or ambiguous input as written.
///
/// # Errors
///
/// When the KDL is malformed.
pub fn format(text: &str) -> Result<String, Mistake> {
    let document = Document::read(text)?;
    let (header, directives) = Directive::ordered(&document);
    let mut form = Form::default();
    form.comments(header, 0);
    for (at, directive) in directives.iter().enumerate() {
        if at > 0 && directives[at - 1].section != directive.section {
            form.gap();
        }
        form.comments(directive.above, 0);
        form.node(directive.node, directive.end, 0);
    }
    form.comments(if directives.is_empty() { text } else { document.footer() }, 0);
    let formatted = form.text();
    if formatted == text {
        return Ok(formatted);
    }
    // A continuation can consume a newly adjacent line, even when every word survived.
    let same = KdlDocument::parse(&formatted).is_ok_and(|parsed| {
        parsed.nodes().len() == directives.len()
            && directives
                .iter()
                .zip(parsed.nodes())
                .all(|(directive, other)| same_node(directive.node.kdl, other))
    });
    Ok(if same { formatted } else { text.to_owned() })
}

/// A top-level directive moves with the comments above it and at the end of its line.
struct Directive<'a> {
    section: Section,
    node: Node<'a>,
    above: &'a str,
    end: &'a str,
}

impl<'a> Directive<'a> {
    fn ordered(document: &'a Document) -> (&'a str, Vec<Self>) {
        let mut nodes = document.nodes().peekable();
        let (header, first) = split_header(nodes.peek().map_or("", |node| leading(node.kdl)));
        let mut directives = Vec::with_capacity(nodes.size_hint().0);
        while let Some(node) = nodes.next() {
            // KDL can omit a comment after a closing brace from the parsed terminator.
            let end = nodes.peek().map_or_else(
                || node.text.len() - document.footer().len(),
                |next| next.kdl.span().offset() - leading(next.kdl).len(),
            );
            let span = node.kdl.span();
            directives.push(Self {
                section: node.keyword().map_or(Section::Checks, Keyword::section),
                node,
                above: if directives.is_empty() { first } else { leading(node.kdl) },
                end: &node.text[span.offset() + span.len()..end],
            });
        }
        directives.sort_by_key(|directive| directive.section);
        (header, directives)
    }
}

/// Check the last blank line and, if it cuts a comment or disabled node, try the first.
/// Parsing every prefix of a long block comment would take quadratic time.
fn split_header(first: &str) -> (&str, &str) {
    let blank =
        |&(at, _): &(usize, &str)| first[..at].trim_end_matches([' ', '\t', '\r']).ends_with('\n');
    let mut lines = first.match_indices('\n').filter(blank);
    for (at, _) in [lines.next_back(), lines.next()].into_iter().flatten() {
        let (header, own) = first.split_at(at + 1);
        if !header.contains("/*") && !header.contains("/-") || KdlDocument::parse(header).is_ok() {
            return (header, own);
        }
    }
    ("", first)
}

/// Compare the tree without spacing. Keep typed input verbatim, including typed entries.
fn same_node(before: &KdlNode, after: &KdlNode) -> bool {
    let mut entries = before.entries().iter().zip(after.entries());
    before.name() == after.name()
        && before.ty().is_none()
        && after.ty().is_none()
        && before.entries().len() == after.entries().len()
        && entries.all(|(a, b)| same_entry(a, b))
        && match (before.children(), after.children()) {
            (Some(a), Some(b)) => {
                a.nodes().len() == b.nodes().len()
                    && a.nodes().iter().zip(b.nodes()).all(|(a, b)| same_node(a, b))
            }
            (None, None) => true,
            _ => false,
        }
}

/// Also compare spelling because KDL equality treats NaN and zero as equal.
fn same_entry(before: &KdlEntry, after: &KdlEntry) -> bool {
    before.ty().is_none()
        && after.ty().is_none()
        && before.name() == after.name()
        && before.value() == after.value()
        && before.format().map(|f| &f.value_repr) == after.format().map(|f| &f.value_repr)
}

/// Only spacing, continuations and node separators may change.
fn content(text: &str) -> impl Iterator<Item = char> {
    text.chars().filter(|ch| !ch.is_whitespace() && !matches!(ch, ';' | '\\'))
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
    /// Adds `node`, `depth` blocks in.
    fn node(&mut self, node: Node, end: &str, depth: usize) {
        let indent = INDENT.repeat(depth);
        self.start(&indent);
        let start = self.text.len();
        self.head(node.kdl, &indent);
        if let Some(children) = node.kdl.children() {
            let line = indent.len() + (self.text.len() - start);
            let width = |inner: &str| line + " { ".len() + inner.len() + " }".len();
            match inline(children).filter(|inner| width(inner) <= WIDE) {
                Some(inner) => self.text.extend([" { ", &inner, " }"]),
                None if children.nodes().is_empty() => self.text.push_str(" {}"),
                None => self.block(node, children, depth),
            }
        }
        // A comment or disabled entry may have no place in the rebuilt head or inline block.
        let span = node.kdl.span();
        let original = &node.text[span.offset()..span.offset() + span.len()];
        if content(original).ne(content(&self.text[start..])) {
            self.text.truncate(start);
            self.text.push_str(original.trim_end_matches([' ', '\t']));
            // A continued line ending in CR would consume the new LF as part of CRLF.
            if self.text.ends_with('\r') {
                self.text.push('\n');
            }
        }
        if end.starts_with("//") {
            self.text.extend([" ", end.trim_end()]);
        }
        self.text.push('\n');
    }

    /// Wrap between words. Indent a continued line one level further.
    fn head(&mut self, node: &KdlNode, indent: &str) {
        let mut width = indent.len();
        for (at, word) in words(node).enumerate() {
            if at > 0 && width + 1 + word.len() + 2 > WIDE {
                self.text.extend([" \\\n", indent, INDENT]);
                width = indent.len() + INDENT.len();
            } else if at > 0 {
                self.text.push(' ');
                width += 1;
            }
            self.text.push_str(&word);
            width += word.len();
        }
    }

    /// Adds `children`, the lines inside a line `depth` blocks in, each on its own line, in braces.
    fn block(&mut self, node: Node, children: &KdlDocument, depth: usize) {
        self.text.push_str(" {\n");
        for (at, child) in node.inside().enumerate() {
            let above = leading(child.kdl);
            self.comments(if at == 0 { above.trim_start() } else { above }, depth + 1);
            let end = child.kdl.format().map(|it| it.terminator.as_str()).unwrap_or_default();
            self.node(child, end, depth + 1);
        }
        let trailing = children.format().map(|it| it.trailing.as_str()).unwrap_or_default();
        self.comments(trailing, depth + 1);
        // A block ends where its last line is.
        self.owed = false;
        self.text.extend([INDENT.repeat(depth).as_str(), "}"]);
    }

    /// Adds the comments in `text`, which is between two lines, `depth` blocks in; a line between them is owed.
    fn comments(&mut self, text: &str, depth: usize) {
        let text = text.trim_end_matches([' ', '\t']);
        if text.contains("/*") || text.contains("/-") {
            // Keep the interior, including any blank lines in a disabled node.
            if text.lines().next().is_some_and(|line| line.trim().is_empty()) {
                self.gap();
            }
            let block = text.strip_suffix('\n').unwrap_or(text).trim_start();
            self.start(&format!("{}{block}\n", INDENT.repeat(depth)));
            return;
        }
        for line in text.lines().map(str::trim) {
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

    /// Starts a line with `text`, after the line between that is owed, except at the start.
    fn start(&mut self, text: &str) {
        if self.owed && !self.text.is_empty() && !self.text.ends_with("\n\n") {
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
fn words(node: &KdlNode) -> impl Iterator<Item = String> + '_ {
    let entries = node.entries().iter().map(entry_text);
    std::iter::once(node.name().to_string()).chain(entries)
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

/// A candidate for a one-line block. The caller checks it against the original node.
fn inline(children: &KdlDocument) -> Option<String> {
    let format = children.format();
    let written =
        format.is_some_and(|it| !it.leading.contains('\n') && !it.trailing.contains('\n'));
    let nodes = children.nodes();
    if !written || nodes.is_empty() {
        return None;
    }
    let each = nodes.iter().map(|node| {
        if leading(node).contains('\n') {
            return None;
        }
        let head = words(node).collect::<Vec<_>>().join(" ");
        match node.children() {
            Some(inner) => Some(format!("{head} {{ {} }}", inline(inner)?)),
            None => Some(head),
        }
    });
    Some(each.collect::<Option<Vec<_>>>()?.join("; "))
}
