//! What a piece of code is, in the word queries and specs write it with.

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, IntoStaticStr, VariantArray};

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
