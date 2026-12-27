//! `short`: limit function length.
//!
//! ```kdl
//! short max=20
//! ```

use sdk::{Context, Finding, Verdict, declaration::Kind};

fn check(ctx: &Context) -> Verdict {
    let max: u32 = ctx.setting.property("max")?;
    let mut found = Vec::new();
    for path in &ctx.area.sources {
        for item in ctx.repository.code(path).declarations() {
            if item.symbol.kind == Kind::Function && item.span.lines > max {
                found.push(Finding::at(path, item.span.first, "function is too long"));
            }
        }
    }
    Ok(found)
}

sdk::rule!(check);
