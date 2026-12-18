use setting::Setting;
use syn::{
    Attribute, Expr, ExprLit, Lit, Meta, MetaNameValue,
    parse::{ParseStream, Parser},
};

use crate::{Place, Programs, Repository, Verdict, contract};

/// What a rule that checks with `check` answers the linter for one line on one place: what it found, or why
/// the line cannot be checked. Its own refusal is told as it is; else what the line has that it never read
/// is refused.
///
/// # Errors
///
/// With why the line cannot be checked.
pub fn serve(
    check: fn(&Setting, &Place, &Repository, &Programs) -> Verdict,
    request: contract::Request,
) -> Result<Vec<contract::Finding>, String> {
    let setting: Setting =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = check(&setting, &Place::from(request), &Repository::default(), &Programs::told())?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    if let Some(refusal) = setting.unread() {
        return Err(refusal.to_string());
    }
    Ok(found.into_iter().map(contract::Finding::from).collect())
}

/// What `source`, a source file, says of itself: its inner doc, as `//!`, `/*! */` or `#![doc = …]` write it,
/// each line with one space less. It is a rule's `about`, and the spec's glossary. A file whose tokens cannot be
/// read says why instead.
#[must_use]
pub fn about(source: &str) -> String {
    inner.parse_str(source).map_or_else(|error| error.to_string(), |docs| docs.join("\n"))
}

/// The inner doc of what `input` begins with, each line with one space less; what follows is passed over.
fn inner(input: ParseStream) -> syn::Result<Vec<String>> {
    let docs =
        Attribute::parse_inner(input)?.into_iter().filter_map(|attribute| match attribute.meta {
            Meta::NameValue(MetaNameValue {
                path,
                value: Expr::Lit(ExprLit { lit: Lit::Str(doc), .. }),
                ..
            }) if path.is_ident("doc") => Some(doc.value()),
            _ => None,
        });
    let docs = docs.map(|doc| doc.strip_prefix(' ').map_or_else(|| doc.clone(), str::to_owned));
    let docs = docs.collect();
    input.step(|cursor| {
        let mut rest = *cursor;
        while let Some((_, next)) = rest.token_tree() {
            rest = next;
        }
        Ok((docs, rest))
    })
}

/// Makes a function the rule of its module. It is said in `lib.rs`.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        impl $crate::contract::Guest for Module {
            fn about() -> String {
                $crate::about(include_str!("lib.rs"))
            }

            fn check(
                request: $crate::contract::Request,
            ) -> Result<Vec<$crate::contract::Finding>, String> {
                $crate::serve($check, request)
            }
        }

        $crate::contract::export!(Module with_types_in $crate::contract);
    };
}

#[cfg(test)]
mod tests {
    use super::about;

    #[test]
    fn a_rule_says_what_its_file_begins_with() {
        let source = "//! One.\n//!\n//!     two\n\nfn f() {}\n";
        assert_eq!(about(source), "One.\n\n    two");
        assert_eq!(about("fn f() {}"), "");
    }

    #[test]
    fn its_doc_is_read_as_rust_writes_it() {
        assert_eq!(about("//! One.\n\n//! Two.\nfn f() {}"), "One.\nTwo.");
        assert_eq!(about("/*! One. */\n#![doc = \"Two.\"]\n#![allow(dead_code)]"), "One. \nTwo.");
        assert_eq!(about("//!\tOne.\r\n//!  two\r\n"), "\tOne.\n two");
    }
}
