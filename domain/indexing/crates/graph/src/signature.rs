//! One line of a declaration, the same in every language: `pub method save(conn: &Conn, count:
//! u32): u32`, `pub class Shop is Store { id: u32 }`.

use lang::{Kind, Node, Param};

/// What `node` is in one line: its kind and name, what it takes and returns, and its `parts`.
pub(crate) fn line<'a>(node: &Node, parts: impl Iterator<Item = &'a Node>) -> String {
    let parts: Vec<String> = parts.map(typed).collect();
    let seen = if node.public { "pub " } else { "" };
    format!("{seen}{}{}", says(node), braced(&parts))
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
