use std::fmt::Display;

use serde::Serialize;

/// What uses something, of one kind, and how a list of it is told.
pub trait User: Display + Serialize + PartialEq {
    /// What is said when there is none, certain or not.
    const NONE: &str;
    /// What is said before those that may be.
    const MAYBE: &str;
    /// Whether JSON leaves out that none may be.
    const HIDES_NO_MAYBE: bool;
}
