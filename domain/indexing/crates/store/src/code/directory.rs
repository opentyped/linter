//! A directory of the code, with all that is below it.

use sea_query::{Expr, ExprTrait as _, IntoColumnRef, extension::sqlite::SqliteBinOper};

/// One, by its path from the root; the root, which is all of the code, is the default. Its path is taken as it
/// is written: `[a]` is itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Directory(String);

impl Directory {
    /// Whether the path in `column` is that of a file in it, or is it.
    pub(crate) fn has(&self, column: impl IntoColumnRef + Copy) -> Expr {
        let Self(path) = self;
        let written = path.replace('[', "[[]").replace('*', "[*]").replace('?', "[?]");
        let below = if path.is_empty() { "*".to_owned() } else { format!("{written}/*") };
        Expr::col(column).binary(SqliteBinOper::Glob, below).or(Expr::col(column).eq(path.as_str()))
    }
}

impl From<String> for Directory {
    fn from(path: String) -> Self {
        Self(path)
    }
}
