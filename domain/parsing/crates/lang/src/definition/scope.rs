//! What a name in code may be besides what is imported by it.

use serde::Deserialize;

use super::{Inheritance, Nesting, Typing};

/// What a name in code may be besides what is imported by it.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// From which of those it extends a type has what comes before what is outside it. The file's
    /// word is `inherited`.
    #[serde(default, rename = "inherited")]
    pub inheritance: Inheritance,
    /// What a module called `a.b` has of `a`. The file's word is `around`.
    #[serde(default, rename = "around")]
    pub nesting: Nesting,
    /// Whether what is imported with everything of something hides what is beside the file.
    #[serde(default)]
    pub hides: bool,
    /// Whether one type may be written in parts, in several files.
    #[serde(default)]
    pub parts: bool,
    /// What types are called.
    #[serde(default)]
    pub types: Typing,
}
