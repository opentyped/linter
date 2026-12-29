//! `single`: flag private functions and methods with long parameter lists and just one direct call.
//!
//! ```kdl
//! single arguments=4
//! ```
//!
//! The call must be in the same file. `arguments` sets the minimum number of explicit parameters,
//! excluding the receiver. It defaults to 4 and must be positive.
//!
//! `path` limits declarations only. Uses count across the repository, excluding tests and imports.
//! The check skips callbacks, direct or mutual recursion and helpers that an unresolved reference
//! might also name. Inline the helper or move it to the type that owns its inputs.
use pathfinding::prelude::strongly_connected_components;
use sdk::{Context, Filter, Finding, Verdict, declaration::Kind};
use std::collections::BTreeMap;

fn check(ctx: &Context) -> Verdict {
    let minimum = ctx.setting.property::<Option<usize>>("arguments")?.unwrap_or(4);
    if minimum == 0 {
        return Err("`arguments` must be positive".into());
    }
    let path: Option<String> = ctx.setting.property("path")?;
    let filter = Filter::from(path);
    let mut found = filter.faults(&ctx.area.sources);
    let mut uses = BTreeMap::new();
    let mut calls = BTreeMap::new();
    for site in ctx.repository.function_uses() {
        if site.called {
            calls.entry(site.caller).or_insert_with(Vec::new).push(site.declaration);
        }
        let direct = site.called && !site.uncertain && site.caller != site.declaration;
        uses.entry(site.declaration)
            .and_modify(|one| *one = None)
            .or_insert_with(|| direct.then_some(site));
    }
    let callers: Vec<_> = calls.keys().copied().collect();
    let next = |id: &_| calls.get(id).cloned().unwrap_or_default();
    for cycle in strongly_connected_components(&callers, next) {
        if cycle.len() > 1 {
            for member in cycle {
                uses.remove(&member);
            }
        }
    }
    for path in filter.select(&ctx.area.sources) {
        for item in ctx.repository.code(path).declarations() {
            let Some(Some(site)) = uses.get(&item.id) else { continue };
            let count = item.signature.params.len();
            if count < minimum
                || site.path != *path
                || !matches!(item.symbol.kind, Kind::Function | Kind::Method)
                || !item.is_private()
            {
                continue;
            }
            let name = item.symbol.name;
            let message = format!(
                "`{name}` takes {count} arguments for one call at {}:{}",
                site.path, site.line
            );
            found.push(Finding::at(path, item.span.first, message)
                .hint("Move the operation to the owner of its inputs, or inline it if it only continues the caller's work."));
        }
    }
    Ok(found)
}

sdk::rule!(check);
