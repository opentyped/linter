//! `empty`: flag fieldless structs and other empty types of the selected kinds.
//!
//! ```kdl
//! empty "struct|enum" path="**/*.rs"
//! ```
//!
//! Every selected struct needs a field, including tuple structs, local structs and structs that
//! implement traits. Other selected types can also define a variant, extend a base class or
//! implement an interface or trait. The check skips those other types directly inside functions or
//! methods.
//!
//! Use `path` to select files where the language identifies all fields. `own=#true` also flags
//! types whose only field borrows another project type. Move stateless functions into the module or
//! onto the borrowed type.

use std::collections::BTreeSet;

use sdk::{
    Context, Declaration, Filter, Finding, Line, Path, Reference, Verdict,
    declaration::{Id, Kind},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let kinds = ctx.kinds()?;
    let path: Option<String> = setting.property("path")?;
    let own = setting.property::<Option<bool>>("own")?.unwrap_or_default();
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let code = repository.code(path);
        let all = code.declarations();
        let mut selected = all.iter().filter(|d| kinds.has(d.symbol.kind)).peekable();
        if selected.peek().is_none() {
            continue;
        }
        code.says_each(Kind::Field)?;
        let references = if own { code.references() } else { Vec::new() };
        let names = declared_names(&references);
        let functions: BTreeSet<Id> = all
            .iter()
            .filter(|d| matches!(d.symbol.kind, Kind::Function | Kind::Method))
            .map(|d| d.id)
            .collect();

        // Report borrows first, then fieldless structs, then other empty types.
        let mut structs = Vec::new();
        let mut others = Vec::new();
        for d in selected {
            let structure = d.symbol.kind == Kind::Struct;
            // Directly local types may have unseen implementations. We still know their fields.
            let local = d.parent.is_some_and(|id| functions.contains(&id));
            let check_empty = structure || (!local && d.signature.implements.is_empty());
            if !check_empty && names.is_empty() {
                continue;
            }
            let body = Body { declaration: d, members: repository.members(d) };
            if !names.is_empty() {
                found.extend(body.only_borrow(path, &names));
            }
            if structure {
                structs.extend(body.empty_struct());
            } else if check_empty {
                others.extend(body.empty_type(path));
            }
        }
        found.extend(structs);
        found.extend(others);
    }
    Ok(found)
}

/// A selected type and the members the reader found for it.
struct Body<'a> {
    declaration: &'a Declaration,
    members: Vec<Declaration>,
}

impl Body<'_> {
    fn empty_struct(&self) -> Option<Finding> {
        if self.members.iter().any(|d| d.symbol.kind == Kind::Field) {
            return None;
        }
        let d = self.declaration;
        let message = format!("`{}` has no fields", d.symbol.name);
        Some(
            Finding::at(&d.symbol.path, d.span.first, message)
                .hint("move stateless functions to the module or remove the struct"),
        )
    }

    fn empty_type(&self, path: &Path) -> Option<Finding> {
        if self.members.iter().any(|d| {
            matches!(d.symbol.kind, Kind::Field | Kind::EnumMember)
                || !d.signature.implements.is_empty()
        }) {
            return None;
        }
        let d = self.declaration;
        let message = format!("`{}` holds nothing, and is made for nothing", d.symbol.name);
        Some(
            Finding::at(path, d.span.first, message)
                .hint("make its functions a module's, or remove it"),
        )
    }

    fn only_borrow(&self, path: &Path, names: &BTreeSet<(Line, &str)>) -> Option<Finding> {
        let mut fields = self.members.iter().filter(|inner| inner.symbol.kind == Kind::Field);
        let field = fields.next().filter(|_| fields.next().is_none())?;
        let kind = field.signature.returns.as_deref()?.strip_prefix('&')?;
        // `&'a mut Wallet<'a>` is a reference to a `Wallet`.
        let plain = kind.split('<').next().unwrap_or_default().trim();
        let other = last_name(plain);
        if !names.contains(&(field.span.first, other)) {
            return None;
        }
        let d = self.declaration;
        let message = format!("`{}` has nothing but a reference to `{other}`", d.symbol.name);
        let hint = format!("what it does is for `{other}` to do, or give it something of its own");
        Some(Finding::at(path, d.span.first, message).hint(hint))
    }
}

fn declared_names(references: &[Reference]) -> BTreeSet<(Line, &str)> {
    references
        .iter()
        .filter(|r| r.declared.is_some())
        .map(|r| (r.line, last_name(r.name.text())))
        .collect()
}

fn last_name(text: &str) -> &str {
    text.rsplit(|it: char| !it.is_alphanumeric() && it != '_').next().unwrap_or_default()
}

sdk::rule!(check);
