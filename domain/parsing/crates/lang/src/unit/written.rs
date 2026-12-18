//! A type as written.

use crate::Span;

/// A type as written, and where.
#[derive(Clone, Debug)]
pub struct WrittenType {
    /// Its text, on one line.
    pub text: String,
    /// Its bytes; none where it has text in it, for then it may be a type in words: `"Wallet"`.
    pub span: Option<Span>,
}
