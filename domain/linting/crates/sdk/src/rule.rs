use setting::Setting;
use syn::{
    Attribute, Expr, ExprLit, Lit, Meta, MetaNameValue,
    parse::{ParseStream, Parser},
};

use crate::{Area, Finding, Programs, Refusal, Repository, Verdict, contract, declaration::Kinds};

/// Inputs and host services for one rule invocation.
#[non_exhaustive]
pub struct Context {
    /// The configured rule. Reading a property marks it as used.
    pub setting: Setting,
    /// Layers and files selected by this line of the spec.
    pub area: Area,
    /// Repository queries share a cache for the lifetime of this check.
    pub repository: Repository,
    /// The host checks each command against the permissions in the spec.
    pub programs: Programs,
}

impl Context {
    /// Parse a rule's single declaration-kind argument, such as `"struct|enum"`.
    ///
    /// # Errors
    /// Refuse invalid kinds and, in areas with code, kinds no project language supports.
    pub fn kinds(&self) -> Result<Kinds, Refusal> {
        let kinds = self.setting.argument()?.parse()?;
        self.repository.languages().admit(&kinds, &self.area)?;
        Ok(kinds)
    }
}

/// Decode one request and reject unused settings only if the rule succeeded.
///
/// # Errors
/// Returns the decoding error, rule refusal or first unread setting, in that order.
pub fn serve(
    check: fn(&Context) -> Verdict,
    request: contract::Request,
) -> Result<Vec<contract::Finding>, String> {
    let found = serve_with_targets(check, request)?;
    Ok(found.into_iter().map(|result| result.finding).collect())
}

/// Run a policy once, keeping the references behind each reported location.
///
/// # Errors
/// Return the decoding error, rule refusal or unread setting.
pub fn serve_with_targets(
    check: fn(&Context) -> Verdict,
    request: contract::Request,
) -> Result<Vec<contract::Attribution>, String> {
    let setting = serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let ctx = Context {
        setting,
        area: Area::from(request),
        repository: Repository::default(),
        programs: Programs::new(),
    };
    let found = check(&ctx)?;
    if let Some(refusal) = ctx.setting.unread() {
        return Err(refusal.to_string());
    }
    Ok(found.into_iter().map(Finding::sent).collect())
}

/// What `source`, a source file, says of itself: its inner doc, as `//!`, `/*! */` or `#![doc = …]` write it,
/// each line with one space less: a rule's `about`. A file whose tokens cannot be read says why instead.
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
        struct Module {
            check: fn(&$crate::Context) -> $crate::Verdict,
        }
        const RULE: Module = Module { check: $check };

        impl $crate::contract::Guest for Module {
            fn about() -> String {
                $crate::about(include_str!("lib.rs"))
            }

            fn check(
                request: $crate::contract::Request,
            ) -> Result<Vec<$crate::contract::Finding>, String> {
                $crate::serve(RULE.check, request)
            }

            fn check_with_targets(
                request: $crate::contract::Request,
            ) -> Result<Vec<$crate::contract::Attribution>, String> {
                $crate::serve_with_targets(RULE.check, request)
            }
        }

        $crate::contract::export!(Module with_types_in $crate::contract::wit);
    };
}

#[cfg(test)]
mod tests {
    use super::{about, serve};
    use crate::{Context, Finding, Line, Verdict, contract::Request};

    fn request() -> Request {
        Request {
            config: r#"{"name":"limit","arguments":[],"properties":{"max":10},"inside":[]}"#.into(),
            layers: vec![],
            beside: vec![],
            within: vec![],
            instances: vec![String::new()],
            files: vec!["lib.rs".into()],
            sources: vec!["lib.rs".into()],
            untracked: vec![],
        }
    }

    #[test]
    fn malformed_config_precedes_callback() {
        let invalid = Request { config: "{".into(), ..request() };
        let message = serve(|_| Err("callback ran".into()), invalid).err();
        assert!(message.is_some_and(|text| text.contains("EOF")));
    }

    #[test]
    fn refusal_precedes_unused_settings() {
        let explicit = serve(|_| Err("rule refused".into()), request()).err();
        assert_eq!(explicit.as_deref(), Some("rule refused"));
        let ignored = serve(|_| Ok(vec![Finding::of_spec("discard")]), request()).err();
        assert_eq!(ignored.as_deref(), Some("`limit` has no property `max`"));
    }

    #[test]
    fn context_preserves_findings() -> Result<(), String> {
        fn check(ctx: &Context) -> Verdict {
            let max: u32 = ctx.setting.property("max")?;
            let finding = Finding::at(&ctx.area.sources[0], Line::from(max), "long");
            Ok(vec![finding.hint("shorten").firm(), Finding::of_spec("second")])
        }
        let findings = serve(check, request())?;
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].path, "lib.rs");
        assert_eq!(findings[0].line, Some(10));
        assert_eq!(findings[0].hint.as_deref(), Some("shorten"));
        assert!(findings[0].firm);
        assert_eq!(findings[1].message, "second");
        Ok(())
    }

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
