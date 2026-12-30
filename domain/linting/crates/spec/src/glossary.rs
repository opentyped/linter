//! `.stopslop/stopslop.spec` defines the architecture in [KDL](https://kdl.dev).
//!
//! ```kdl
//! language "https://…/rust.toml"
//!
//! rule "uses" "https://…/uses.wasm"
//! rule "flow" "https://…/flow.wasm"
//! rule "cycles" "https://…/cycles.wasm"
//! rule "each" "https://…/each.wasm"
//! rule "answers" "rules/answers.wasm" { run "scripts/answers" }
//!
//! ignore "vendor/**" reason="others wrote it"
//! tests "**/tests/**"
//!
//! connect "apps/stopslop/ui/src/api/http.ts" "apps/stopslop/src/api.rs" via="http"
//!
//! flow
//! cycles "files"
//! answers
//!
//! layer "packages" "packages/*" {
//!     describe std "generic: they know nothing of this project"
//!     uses
//! }
//! layer "apps" "apps/*" {
//!     describe entrypoint "what people run"
//!     uses "packages"
//!     each "function" { lines max=50; except "apps/old/**" reason="it goes away in May" }
//!     layer "models" "src/models" { uses }
//!     layer "api" "src/api" { uses "models" }
//! }
//! ```
//!
//! - `language` and `rule` name modules, by a URL or a path from the root. `stopslop add <name>`
//!   writes these lines. A rule runs programs only when `run` says which.
//! - `architect "<path>"` is preserved for older specs. Workflows use the project catalog.
//! - At the top level, `connect "app.ts" "tool.rs" via="cli"` declares a runtime call from
//!   the first file to the second. A resolved import comes from source code. `uses` grants
//!   permission without declaring a call. Give two distinct, exact project-relative paths
//!   with `/` separators. The required `via` names the transport, such as `http` or `cli`,
//!   and matches `[a-z][a-z0-9_-]{0,31}`. An explicit `rule "connect"` keeps that name
//!   for the custom rule throughout the spec.
//! - `layer "<name>" "<path>"…` is a set of directories or files; `*` is one name and `**` any
//!   number of them. Each directory a path matches is an instance of it: with `"apps/*"`, every
//!   app is one. Layers nest, and those inside have paths from the instance around them. Those
//!   beside each other are written the most generic first: each may use only those before it.
//!   Use `describe` with a level and purpose. From the bottom up, `std` works in any project,
//!   `external` suits other projects in the same field, `domain` owns this project's rules and
//!   `entrypoint` assembles the application. Children inherit their parent's level.
//!   The `flow` check reports dependencies on a more specific level.
//!   The Layers view groups code by the nearest explicit level. Repeat the level on a child
//!   to show it separately. Within one level, resolved imports put callers above dependencies.
//!   If `io` imports `strings`, put `strings` first and allow `uses "strings"` in `io`.
//!   A permission alone creates no arrow. Members of a cycle share a row.
//! - Any other line is a check: a rule's name, and what that takes. A `path=` it takes is written as a
//!   layer's path: `**/*.rs` is in every directory. At the top it holds
//!   everywhere, in a layer for what is in it. `stopslop describe <rule>` says what it takes.
//! - `except "<path>"… reason="…"` in a check leaves files out of it.
//! - `allow` checks source comments. Start the first line of a regular comment with
//!   `stopslop:allow <rule> -- <reason>`. Put it after code for that line, or directly above a
//!   statement or declaration for its full span. Use `stopslop:allow-file <rule> -- <reason>`
//!   for the whole file. Use the rule name from the spec. Missing reasons, unknown rules and
//!   unused allowances are reported. Firm findings cannot be suppressed.
//! - `ignore` leaves files out of everything, beside what Git ignores. `tests` says what more is
//!   test code as a whole: what a language has its tests in, or marks as one, is known already.
//!
//! Use layer patterns for files that follow the same rules. When a runtime call crosses a
//! boundary that imports cannot show, keep its declared paths up to date as files move.
//!
//! Whatever is written and means nothing is an error or a finding: a misspelled property, a path
//! that matches no file, an allowance nothing needs.
//!
//! `stopslop fmt` groups languages, rules, scopes, connections, global checks and layers in
//! that order. Comments stay with the lines they introduce. `check` requires this form.
//!
//! `stopslop lock` records the current spec and pins each remote module by its SHA-256.
//! `stopslop check` refuses a changed spec until it is locked again. It reports all current
//! findings and counts justified exceptions separately. Firm findings cannot be exempted.

use std::iter::successors;

use syn::{
    Attribute, Expr, ExprLit, Lit,
    parse::{ParseStream, Parser},
};

/// What the spec's own words mean, as points: what this file starts with.
#[derive(Clone, Debug)]
pub struct Glossary(String);

impl Glossary {
    /// All of it, in Markdown.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }

    /// The glossary entries that mention this keyword or source directive.
    #[must_use]
    pub fn about(&self, word: &str) -> Option<String> {
        // A point speaks of it with it in backticks, alone or as it starts a line, as `` `except "<path>"` ``.
        let spans = [format!("`{word}`"), format!("`{word} ")];
        let speaks = |point: &String| spans.iter().any(|span| point.contains(span));
        let points: Vec<String> = self.points().into_iter().filter(speaks).collect();
        (!points.is_empty()).then(|| {
            let head = if word == "allow" || word.starts_with("stopslop:") {
                "Source comments\n".to_owned()
            } else {
                format!("`{word}` is a spec keyword. `stopslop describe stopslop.spec` has all of them.\n")
            };
            let points = points.iter().map(|point| format!("- {point}"));
            [head].into_iter().chain(points).collect::<Vec<_>>().join("\n") + "\n"
        })
    }

    /// Its points, in order: each line that starts with `- `, with those that go on from it.
    fn points(&self) -> Vec<String> {
        let mut points: Vec<String> = Vec::new();
        for line in self.0.lines() {
            match (line.strip_prefix("- "), points.last_mut()) {
                (Some(point), _) => points.push(point.to_owned()),
                (None, Some(last)) if line.starts_with("  ") => {
                    last.push(' ');
                    last.push_str(line.trim());
                }
                _ => {}
            }
        }
        points
    }
}

/// The one there is, kept in this file: its inner doc as syn reads it, each line one space less, as a rule's
/// `about` is read. A file whose tokens cannot be read says why instead.
impl Default for Glossary {
    fn default() -> Self {
        let docs = inner.parse_str(include_str!("glossary.rs"));
        Self(docs.map_or_else(|error| error.to_string(), |docs| docs.join("\n")))
    }
}

/// The doc of each inner attribute `input` begins with, without the space it starts with; the tokens after them
/// are passed over.
fn inner(input: ParseStream) -> syn::Result<Vec<String>> {
    let doc = |attribute: Attribute| {
        let doc = attribute.meta.require_name_value().ok().filter(|it| it.path.is_ident("doc"))?;
        let Expr::Lit(ExprLit { lit: Lit::Str(text), .. }) = &doc.value else { return None };
        let text = text.value();
        Some(text.strip_prefix(' ').map_or_else(|| text.clone(), str::to_owned))
    };
    let docs = Attribute::parse_inner(input)?.into_iter().filter_map(doc).collect();
    input.step(|cursor| {
        let tokens = successors(Some(*cursor), |it| it.token_tree().map(|(_, next)| next));
        Ok((docs, tokens.fold(*cursor, |_, last| last)))
    })
}

#[cfg(test)]
mod tests {
    use syn::parse::Parser;

    use super::inner;

    #[test]
    fn its_doc_is_read_as_a_rule_reads_its_own() {
        let read = |source: &str| inner.parse_str(source).map(|docs| docs.join("\n"));
        assert_eq!(
            read("//! One.\n//!\n//!     two\n\nfn f() {}\n").ok().as_deref(),
            Some("One.\n\n    two")
        );
        assert_eq!(read("//! One.\n\n//! Two.\nfn f() {}").ok().as_deref(), Some("One.\nTwo."));
        let blocks = read("/*! One. */\n#![doc = \"Two.\"]\n#![allow(dead_code)]");
        assert_eq!(blocks.ok().as_deref(), Some("One. \nTwo."));
        assert_eq!(read("//!\tOne.\r\n//!  two\r\n").ok().as_deref(), Some("\tOne.\n two"));
    }
}
