//! A declaration's signature: what the types it writes were found to be, and the whole of it in one line, the same
//! in every language: `pub method save(conn: &Conn, count: u32): u32`, `pub class Shop is Store { id: u32 }`.

use lang::{
    DeclarationId,
    unit::declaration::{Kind, Param},
};

use crate::Target;

/// What the types a declaration's signature writes were found to be, among the project's.
#[derive(Clone, Debug, Default)]
pub struct Types {
    /// The type of the project it returns, or its field is of.
    pub makes: Option<DeclarationId>,
    /// The type of the project it is a member of, wherever it is written.
    pub owner: Option<DeclarationId>,
    /// What the type of each of its parameters is.
    pub params: Vec<ParamType>,
    /// Where the type it is written for leads: of an `impl`, the type its name says; of a method
    /// written outside its type, its receiver's.
    pub receiver: Option<Target>,
    /// Of an `impl`, where each name it says it implements leads, in their order.
    pub implemented: Vec<Target>,
}

/// What the type a parameter is written with was found to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParamType {
    /// Not known: not written, or naming what was not found.
    #[default]
    Unknown,
    /// This declaration of the project: of `&Wallet`, not of `Vec<Wallet>`.
    Of(DeclarationId),
    /// Nothing of the project: all it names is from outside.
    Outside,
}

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
