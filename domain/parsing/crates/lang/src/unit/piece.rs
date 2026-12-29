//! One piece of code, and what it is.

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, IntoStaticStr, VariantArray};

use super::Renumber;
use position::{Lines, Span};

use crate::DeclarationId;

/// One piece of code inside a declaration.
#[derive(Clone, Debug)]
pub struct Piece {
    /// What it is.
    pub shape: Shape,
    /// The piece around it, by its place among its file's.
    pub parent: Option<u32>,
    /// The declaration it is in.
    pub declaration: DeclarationId,
    /// Its byte range in the parsed source, before trimming or normalizing its text.
    pub span: Span,
    /// The lines it is on.
    pub lines: Lines,
    /// Whether an attribute says it: it is of a declaration, and not in its code.
    pub attribute: bool,
    /// What is called, or a literal or comment, as written; nothing of other shapes.
    pub text: String,
}

impl Renumber for Piece {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}

/// What code inside a declaration is.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Display,
    EnumString,
    IntoStaticStr,
    VariantArray,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
#[expect(missing_docs, reason = "each is its own name")]
pub enum Shape {
    Branch,
    Arm,
    Match,
    Loop,
    Closure,
    Call,
    Return,
    Literal,
    Comment,
}
