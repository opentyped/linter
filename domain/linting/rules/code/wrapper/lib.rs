//! `wrapper`: flag private Rust free functions that only forward their arguments.
//! Methods and associated functions in `impl` blocks, trait members, public APIs and tests are excluded.
//!
//! ```kdl
//! wrapper path="**/*.rs"
//! ```
//!
//! A wrapper uses each parameter once in a call, by value or by reference.
//! A fixed constructor may supply the receiver. Awaiting the call or testing
//! its result with a simple `matches!` still counts, as does reuse as a callback.

use sdk::{Context, Filter, Finding, Line, Path, Verdict, declaration::Kind};
use std::collections::BTreeSet;
use syn::{
    Attribute, Expr, FnArg, Item, ItemFn, Meta, Pat, Stmt, Token, Visibility, parse::ParseStream,
    punctuated::Punctuated,
};

fn check(ctx: &Context) -> Verdict {
    let path: Option<String> = ctx.setting.property("path")?;
    let filter = Filter::from(path);
    let mut found = filter.faults(&ctx.area.sources);
    for path in filter.select(&ctx.area.sources).filter(|p| {
        std::path::Path::new(p.text()).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
    }) {
        let declarations = ctx.repository.code(path).declarations();
        let candidates: BTreeSet<_> = declarations
            .iter()
            .filter(|d| d.symbol.kind == Kind::Function && !d.signature.params.is_empty())
            .map(|d| (d.span.first, d.symbol.name.as_str()))
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let text = ctx
            .repository
            .file(path)
            .text()?
            .ok_or_else(|| format!("cannot read Rust source in {path}"))?;
        let file = syn::parse_file(&text)
            .map_err(|e| format!("{path}: cannot parse Rust function bodies. {e}"))?;
        let mut review = Review { path, candidates, found: &mut found };
        review.items(&file.attrs, &file.items);
    }
    Ok(found)
}

struct Review<'a> {
    path: &'a Path,
    candidates: BTreeSet<(Line, &'a str)>,
    found: &'a mut Vec<Finding>,
}

impl Review<'_> {
    fn items(&mut self, attrs: &[Attribute], items: &[Item]) {
        if test_only(attrs) {
            return;
        }
        for item in items {
            match item {
                Item::Fn(f) if !test_only(&f.attrs) => self.function(f),
                Item::Mod(m) => {
                    if let Some((_, nested)) = &m.content {
                        self.items(&m.attrs, nested);
                    }
                }
                _ => {}
            }
        }
    }

    fn function(&mut self, f: &ItemFn) {
        let sig = &f.sig;
        // The index starts at the first modifier, which may be above `fn`.
        let start = match &f.vis {
            Visibility::Restricted(vis) if vis.path.is_ident("self") => vis.pub_token.span,
            Visibility::Inherited => sig
                .constness
                .as_ref()
                .map(|c| c.span)
                .or_else(|| sig.asyncness.as_ref().map(|a| a.span))
                .unwrap_or(sig.fn_token.span),
            _ => return,
        };
        let name = sig.ident.to_string();
        if !self.candidates.contains(&(line(start), name.as_str())) || !wrapper(f) {
            return;
        }
        let message = format!("`{name}` only wraps one call");
        self.found.push(Finding::at(self.path, line(sig.fn_token.span), message).hint(
            "Inline the expression at its uses. Keep a separate function for a decision it owns.",
        ));
    }
}

fn line(span: proc_macro2::Span) -> Line {
    Line::from(u32::try_from(span.start().line).unwrap_or_default())
}

fn test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let path = attr.path();
        path.segments.last().is_some_and(|s| s.ident == "test")
            || (path.is_ident("cfg") && requires_test(&attr.meta))
    })
}

// A conjunction needs only one test-only condition. Every alternative must require it.
fn requires_test(meta: &Meta) -> bool {
    let Meta::List(list) = meta else {
        return matches!(meta, Meta::Path(path) if path.is_ident("test"));
    };
    let Ok(conditions) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
    else {
        return false;
    };
    if list.path.is_ident("any") {
        conditions.iter().all(requires_test)
    } else {
        (list.path.is_ident("cfg") || list.path.is_ident("all"))
            && conditions.iter().any(requires_test)
    }
}

fn wrapper(f: &ItemFn) -> bool {
    if f.sig.abi.is_some() || !matches!(f.sig.safety, syn::Safety::Default) {
        return false;
    }
    let [stmt] = f.block.stmts.as_slice() else { return false };
    let parameters = f.sig.inputs.iter().map(|arg| {
        let FnArg::Typed(value) = arg else { return None };
        let Pat::Ident(name) = value.pat.as_ref() else { return None };
        name.subpat.is_none().then(|| name.ident.to_string())
    });
    parameters.collect::<Option<_>>().is_some_and(|inputs| delegates(stmt, inputs))
}

fn delegates(stmt: &Stmt, params: BTreeSet<String>) -> bool {
    let mut expr = match stmt {
        Stmt::Macro(m) => return matches_call(&m.mac, params),
        Stmt::Expr(expr, _) => unparen(expr),
        _ => return false,
    };
    if let Expr::Return(r) = expr {
        let Some(value) = &r.expr else { return false };
        expr = unparen(value);
    }
    match expr {
        Expr::Macro(m) => matches_call(&m.mac, params),
        _ => forwards(expr, params),
    }
}

fn matches_call(mac: &syn::Macro, params: BTreeSet<String>) -> bool {
    let path = &mac.path.segments;
    let standard = path.len() == 2
        && (path[0].ident == "core" || path[0].ident == "std")
        && path[1].ident == "matches";
    (mac.path.is_ident("matches") || standard)
        && mac
            .parse_body_with(matched)
            .is_ok_and(|(call, pat)| simple_pattern(&pat) && forwards(&call, params))
}

fn matched(input: ParseStream) -> syn::Result<(Expr, Pat)> {
    let call = input.parse()?;
    input.parse::<Token![,]>()?;
    let pat = Pat::parse_single(input)?;
    input.parse::<Option<Token![,]>>()?;
    Ok((call, pat))
}

fn simple_pattern(pat: &Pat) -> bool {
    match pat {
        Pat::Path(_) | Pat::Wild(_) | Pat::Lit(_) => true,
        Pat::Ident(name) => name.subpat.is_none(),
        Pat::Paren(group) => simple_pattern(&group.pat),
        Pat::TupleStruct(variant) => variant.elems.iter().all(simple_pattern),
        _ => false,
    }
}

fn unparen(mut expr: &Expr) -> &Expr {
    while let Expr::Paren(group) = expr {
        expr = &group.expr;
    }
    expr
}

/// Each input must be consumed exactly once, including a callable parameter.
fn forwards(expr: &Expr, mut params: BTreeSet<String>) -> bool {
    let expr = match unparen(expr) {
        Expr::Await(wait) => unparen(&wait.base),
        other => other,
    };
    let valid = match expr {
        Expr::Call(call) => {
            let Expr::Path(callee) = unparen(&call.func) else { return false };
            if let Some(id) = callee.path.get_ident() {
                params.remove(&id.to_string());
            }
            call.args.iter().all(|arg| argument(arg, &mut params))
        }
        Expr::MethodCall(call) => {
            (fixed_constructor(&call.receiver, &params) || argument(&call.receiver, &mut params))
                && call.args.iter().all(|arg| argument(arg, &mut params))
        }
        _ => false,
    };
    valid && params.is_empty()
}

fn fixed_constructor(expr: &Expr, params: &BTreeSet<String>) -> bool {
    let Expr::Call(call) = unparen(expr) else { return false };
    let fixed =
        |p: &syn::ExprPath| p.path.get_ident().is_none_or(|id| !params.contains(&id.to_string()));
    matches!(unparen(&call.func), Expr::Path(p) if fixed(p))
        && call.args.iter().all(|arg| match unparen(arg) {
            Expr::Lit(_) => true,
            Expr::Path(p) => fixed(p),
            _ => false,
        })
}

fn argument(expr: &Expr, params: &mut BTreeSet<String>) -> bool {
    let expr = match unparen(expr) {
        Expr::Reference(borrow) => unparen(&borrow.expr),
        other => other,
    };
    let Expr::Path(p) = expr else { return false };
    p.path.get_ident().is_some_and(|id| params.remove(&id.to_string()))
}

sdk::rule!(check);
