use kdl::{KdlDocument, KdlValue};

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
}

impl<'a> Document<'a> {
    /// `text` as KDL.
    ///
    /// # Errors
    ///
    /// When it is none, at its first mistake.
    pub(crate) fn read(text: &'a str) -> Result<Self, Mistake> {
        let kdl = KdlDocument::parse(text).map_err(|error| {
            let problem = error.diagnostics.first();
            let line = Line::at(text, problem.map_or(0, |problem| problem.span.offset()));
            let said = problem.map_or_else(|| error.to_string(), ToString::to_string);
            Mistake::new(line, said)
        })?;
        Ok(Self { kdl, text })
    }

    /// What is written after its last line: lines between, and comments.
    pub(crate) fn footer(&self) -> &str {
        self.kdl.format().map(|format| format.trailing.as_str()).unwrap_or_default()
    }

    /// Its lines at the top; what is commented out is none.
    pub(crate) fn nodes(&self) -> Vec<Node<'_>> {
        // A check may precede its rule. Resolve the name once for the whole spec, even in fmt.
        let nodes = self.kdl.nodes();
        let connect_rule = nodes.iter().any(|node| {
            node.name().value() == "rule"
                && node.get(0).and_then(KdlValue::as_string) == Some("connect")
        });
        nodes.iter().map(|kdl| Node { kdl, text: self.text, connect_rule }).collect()
    }

    /// Its last line at the top that starts with `keyword`.
    pub(crate) fn last(&self, keyword: Keyword) -> Option<Node<'_>> {
        self.nodes().into_iter().rfind(|node| node.keyword() == Some(keyword))
    }

    /// Its text with `node`, a node as text, after `after`, or first; and the line it is on. It goes after the whole
    /// of `after`: what it holds inside, the lines it goes on to with `\`, and a comment at its end. All else stays
    /// as it was.
    pub(crate) fn with_node(&self, node: &str, after: Option<Node>) -> (String, Line) {
        let Some(after) = after else {
            return (format!("{node}\n{}", self.text), Line::at(self.text, 0));
        };
        let end = after.end();
        let more = format!("{}\n{node}{}", &self.text[..end], &self.text[end..]);
        let at = Line::at(&more, end + 1);
        (more, at)
    }
}

/// Read the written structure without resolving modules or running rules.
///
/// # Errors
/// Reports malformed KDL or duplicate properties at their source line.
pub fn syntax(text: &str) -> Result<Vec<Statement>, Mistake> {
    Document::read(text)?.nodes().into_iter().map(Node::statement).collect()
}
