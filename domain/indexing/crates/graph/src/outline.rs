//! Code without what is inside of it: every declaration as it is named, taken and returned, the
//! same in every language.

use lang::{Kind, Node, Param};

use crate::Graph;

/// Code in signatures.
pub struct Outline<'a>(pub &'a Graph);

impl Outline<'_> {
    /// What `node` is in one line: its kind and name, what it takes and returns, and what is in it.
    #[must_use]
    pub fn says(&self, node: &Node) -> String {
        let nodes = self.0.nodes_of(&self.0.files[node.file as usize]);
        let parts = nodes.iter().filter(|part| part.parent == Some(node.id));
        let parts: Vec<String> = parts.filter(|part| is_part(part.kind)).map(typed).collect();
        let seen = if node.public { "pub " } else { "" };
        format!("{seen}{}{}", says(node), braced(&parts))
    }
}

/// Whether a `kind` is said with what it is in, and not on a line of its own.
const fn is_part(kind: Kind) -> bool {
    matches!(kind, Kind::Field | Kind::EnumMember)
}

fn braced(parts: &[String]) -> String {
    if parts.is_empty() { String::new() } else { format!(" {{ {} }}", parts.join(", ")) }
}

/// What `node` is, its name, what it takes and returns, and what it is by declaring it.
fn says(node: &Node) -> String {
    let signature = &node.signature;
    let callable = matches!(node.kind, Kind::Function | Kind::Method);
    let taken = if callable { taken(&signature.params) } else { String::new() };
    let returns = signature.kind.as_ref().map(|kind| format!(": {}", one_line(kind)));
    let is = signature.implements.iter().map(|name| one_line(name)).collect::<Vec<_>>();
    let is = if is.is_empty() { String::new() } else { format!(" is {}", is.join(", ")) };
    format!("{} {}{taken}{}{is}", node.kind, node.name, returns.unwrap_or_default())
}

/// The name of `node`, and its type when that is written.
fn typed(node: &Node) -> String {
    let kind = node.signature.kind.as_ref();
    kind.map_or_else(|| node.name.clone(), |kind| format!("{}: {}", node.name, one_line(kind)))
}

fn taken(params: &[Param]) -> String {
    let one = |param: &Param| match &param.kind {
        Some(kind) => format!("{}: {}", one_line(&param.name), one_line(kind)),
        None => one_line(&param.name),
    };
    format!("({})", params.iter().map(one).collect::<Vec<_>>().join(", "))
}

/// `text` as it is written, its lines and spaces made one.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
