//! One line of a declaration, the same in every language: `pub method save(conn: &Conn, count:
//! u32): u32`, `pub class Shop is Store { id: u32 }`.

use lang::unit::declaration::{Kind, Param};

/// What `declaration` is in one line: its kind and name, what it takes and returns, and its
/// `parts`.
pub(crate) fn line<'a>(
    declaration: &lang::Declaration,
    parts: impl Iterator<Item = &'a lang::Declaration>,
) -> String {
    let parts: Vec<String> = parts.map(typed).collect();
    let seen = if declaration.public { "pub " } else { "" };
    format!("{seen}{}{}", says(declaration), braced(&parts))
}

fn braced(parts: &[String]) -> String {
    if parts.is_empty() { String::new() } else { format!(" {{ {} }}", parts.join(", ")) }
}

/// What `declaration` is, its name, what it takes and returns, and what it is by declaring it.
fn says(declaration: &lang::Declaration) -> String {
    let lang::Declaration { kind, name, signature, .. } = declaration;
    let callable = matches!(kind, Kind::Function | Kind::Method);
    let taken = if callable { taken(&signature.params) } else { String::new() };
    let returns = signature.returns.as_ref().map(|kind| format!(": {}", one_line(kind)));
    let is = signature.implements.iter().map(|name| one_line(name)).collect::<Vec<_>>();
    let is = if is.is_empty() { String::new() } else { format!(" is {}", is.join(", ")) };
    format!("{kind} {name}{taken}{}{is}", returns.unwrap_or_default())
}

/// The name of `declaration`, and its type when that is written.
fn typed(declaration: &lang::Declaration) -> String {
    let (name, kind) = (&declaration.name, declaration.signature.returns.as_ref());
    kind.map_or_else(|| name.clone(), |kind| format!("{name}: {}", one_line(kind)))
}

fn taken(params: &[Param]) -> String {
    let one = |param: &Param| match &param.written {
        Some(kind) => format!("{}: {}", one_line(&param.name), one_line(&kind.text)),
        None => one_line(&param.name),
    };
    format!("({})", params.iter().map(one).collect::<Vec<_>>().join(", "))
}

/// `text` as it is written, its lines and spaces made one.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
