use kdl::{KdlDocument, KdlValue};
use position::LineIndex;

use crate::{
    keyword::Keyword,
    line::Line,
    mistake::Mistake,
    node::{Node, Statement},
};

/// A text read as KDL, every byte of it kept.
#[derive(Debug)]
pub(crate) struct Document<'a> {
    kdl: KdlDocument,
    text: &'a str,
    lines: LineIndex,
    connect_rule: bool,
}

impl<'a> Document<'a> {
    /// `text` as KDL.
    ///
    /// # Errors
    ///
    /// When it is none, at its first mistake.
    pub(crate) fn read(text: &'a str) -> Result<Self, Mistake> {
        let lines = LineIndex::from(text);
        let kdl = KdlDocument::parse(text).map_err(|error| {
            let problem = error.diagnostics.first();
            let line = Line(lines.line_at(problem.map_or(0, |problem| problem.span.offset())));
            let said = problem.map_or_else(|| error.to_string(), ToString::to_string);
            Mistake::new(line, said)
        })?;
        // A check may precede its rule. Resolve the name once, including when formatting.
        let connect_rule = kdl.nodes().iter().any(|node| {
            node.name().value() == "rule"
                && node.get(0).and_then(KdlValue::as_string) == Some("connect")
        });
        Ok(Self { kdl, text, lines, connect_rule })
    }

    /// What is written after its last line: lines between, and comments.
    pub(crate) fn footer(&self) -> &str {
        self.kdl.format().map(|format| format.trailing.as_str()).unwrap_or_default()
    }

    /// Active top-level directives in source order.
    pub(crate) fn nodes(&self) -> impl DoubleEndedIterator<Item = Node<'_>> {
        self.kdl.nodes().iter().map(|kdl| Node {
            kdl,
            text: self.text,
            lines: &self.lines,
            connect_rule: self.connect_rule,
        })
    }

    /// Its last line at the top that starts with `keyword`.
    pub(crate) fn last(&self, keyword: Keyword) -> Option<Node<'_>> {
        self.nodes().rfind(|node| node.keyword() == Some(keyword))
    }

    /// Its text with `node`, a node as text, after `after`, or first; and the line it is on. It goes after the whole
    /// of `after`: what it holds inside, the lines it goes on to with `\`, and a comment at its end. All else stays
    /// as it was.
    pub(crate) fn with_node(&self, node: &str, after: Option<Node>) -> (String, Line) {
        let Some(after) = after else {
            return (format!("{node}\n{}", self.text), Line(1.into()));
        };
        let end = after.end();
        let more = format!("{}\n{node}{}", &self.text[..end], &self.text[end..]);
        let at = Line(self.lines.line_at(end).next());
        (more, at)
    }
}

/// Read the written structure without resolving modules or running rules.
///
/// # Errors
/// Reports malformed KDL or duplicate properties at their source line.
pub fn syntax(text: &str) -> Result<Vec<Statement>, Mistake> {
    Document::read(text)?.nodes().map(Node::statement).collect()
}
