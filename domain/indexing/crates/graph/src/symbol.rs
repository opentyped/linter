//! The symbol table: every declaration and import of the program, indexed each way a name is
//! looked for.

mod arity;
mod declaration;
mod id;
mod import;
mod member;
mod namespace;
mod nested;
mod overload;
mod partial;
mod prelude;
mod qualified;
mod table;

pub(crate) use arity::ArityMap;
pub(crate) use declaration::Declaration;
pub(crate) use id::Id;
pub(crate) use import::{ImportMap, kept};
pub(crate) use member::MemberMap;
pub(crate) use namespace::{Namespace, NamespaceMap};
pub(crate) use nested::NestedMap;
pub(crate) use overload::Overloads;
pub(crate) use partial::PartialMap;
pub(crate) use prelude::PreludeMap;
pub(crate) use qualified::QualifiedMap;
pub(crate) use table::Table;
