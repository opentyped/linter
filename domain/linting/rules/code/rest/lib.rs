//! `rest`: check handler names and body types for Rust `#[utoipa::path]` operations.
//!
//! ```kdl
//! rest path="src/api/routes/**/*.rs" {
//!     get "list" "read"
//!     post "create"
//!     put "put"
//!     patch "patch"
//!     delete "delete"
//!     response "User"
//! }
//! ```
//!
//! Each file matched by `path` needs an operation. List allowed handler names once per HTTP method.
//! Unlisted methods fail. For `create`, name declared request and 2xx bodies `CreateRequest` and
//! `CreateResponse`. Errors and absent bodies need no placeholder types.
//!
//! Set `request="RequestBody"` and `response="ResponseBody"` beside `path` to change suffixes.
//! Inside the block, `request` and `response` add shared names to the derived `PascalCase` names.
//!
//! With `reply="Reply"`, handlers returning `Reply<T>` or `api::Reply<T>` need at least one 2xx
//! response. Each 2xx response, even 204, needs a body matching `T`. `Vec<T>` matches `[T]`.
//! Nesting and `Option` must match. The check ignores references, `Box`, `inline` and module
//! prefixes. Aliases match by written name. Other generic payloads fail. Other return types get
//! naming checks only, including generic body names.

mod body;
mod operation;

use operation::Operation;
use sdk::{Context, Filter, Finding, Line, Path, Refusal, Setting, Verdict};
use std::collections::BTreeMap;
use syn::{Attribute, Ident, visit::Visit};
use text::Case;

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let policy = Policy::read(setting)?;
    let glob: String = setting.property("path")?;
    let filter = Filter::from(Some(glob));
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let text =
            repository.file(path).text()?.ok_or_else(|| format!("{path}: expected Rust source"))?;
        let file = syn::parse_file(&text).map_err(|e| format!("{path}: {e}"))?;
        let mut review = Review { policy: &policy, path, found: &mut found, count: 0 };
        review.visit_file(&file);
        if review.count == 0 {
            found.push(Finding::at(
                path,
                None,
                "no #[utoipa::path] operations in this resource file",
            ));
        }
    }
    Ok(found)
}

struct Policy {
    names: BTreeMap<String, Vec<String>>,
    request: String,
    response: String,
    reply: Option<String>,
}

impl Policy {
    fn read(setting: &Setting) -> Result<Self, Refusal> {
        let mut names = BTreeMap::new();
        for rule in setting.inside() {
            let key = rule.name();
            if !operation::method(key) && !matches!(key, "request" | "response") {
                return Err(format!("unknown REST convention `{key}`").into());
            }
            let words = rule.texts()?;
            if words.is_empty() || names.insert(key.to_owned(), words).is_some() {
                return Err(
                    format!("list the allowed names for `{key}` on one nonempty line").into()
                );
            }
        }
        let request =
            setting.property::<Option<String>>("request")?.unwrap_or_else(|| "Request".into());
        let response =
            setting.property::<Option<String>>("response")?.unwrap_or_else(|| "Response".into());
        let reply = setting.property::<Option<String>>("reply")?;
        if let Some(name) = &reply
            && syn::parse_str::<Ident>(name).is_err()
        {
            return Err("reply must name a Rust wrapper such as Reply".to_owned().into());
        }
        Ok(Self { names, request, response, reply })
    }

    fn allows(&self, key: &str, name: &str) -> bool {
        self.names.get(key).is_some_and(|names| names.iter().any(|it| it == name))
    }
}

struct Review<'a> {
    policy: &'a Policy,
    path: &'a Path,
    found: &'a mut Vec<Finding>,
    count: usize,
}

impl Visit<'_> for Review<'_> {
    fn visit_item_fn(&mut self, i: &syn::ItemFn) {
        self.inspect(&i.sig, &i.attrs);
    }

    fn visit_impl_item(&mut self, i: &syn::ImplItem) {
        if let syn::ImplItem::Fn(item) = i {
            self.inspect(&item.sig, &item.attrs);
        }
    }
}

impl Review<'_> {
    fn inspect(&mut self, sig: &syn::Signature, attrs: &[Attribute]) {
        let name = &sig.ident;
        for attr in attrs.iter().filter(|a| operation::annotated(a)) {
            self.count += 1;
            let line = u32::try_from(name.span().start().line).unwrap_or(1).into();
            match attr.parse_args::<Operation>() {
                Ok(op) => {
                    self.operation(line, &name.to_string(), &op);
                    if let Some(wrapper) = &self.policy.reply
                        && let Err(reason) = op.compare(&sig.output, wrapper)
                    {
                        self.report(line, format!("`{name}` {reason}"));
                    }
                }
                Err(error) => self.report(line, format!("cannot check `{name}`: {error}")),
            }
        }
    }

    fn operation(&mut self, line: Line, name: &str, op: &Operation) {
        for method in &op.methods {
            if !self.policy.allows(method, name) {
                let allowed = self.policy.names.get(method).map_or_else(
                    || "no handlers configured".to_owned(),
                    |names| names.join(" or "),
                );
                self.report(
                    line,
                    format!("{} handler `{name}`: expected {allowed}", method.to_uppercase()),
                );
                return;
            }
        }
        let action = Case::Pascal.write(name);
        for (role, body) in &op.bodies {
            let ty = &body.name;
            let suffix =
                if *role == "request" { &self.policy.request } else { &self.policy.response };
            let expected = format!("{action}{suffix}");
            if ty != &expected && !self.policy.allows(role, ty) {
                self.report(line, format!("`{name}` {role} body `{ty}`: expected `{expected}`"));
            }
        }
    }

    fn report(&mut self, line: Line, message: String) {
        self.found.push(Finding::at(self.path, line, message));
    }
}

sdk::rule!(check);
