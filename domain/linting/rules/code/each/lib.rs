//! `each`: check the names, signatures, size or members of selected declarations.
//!
//! ```kdl
//! each "trait" { has "method" max=10 }
//! each "function" public=#true {
//!     name "get_*|find_*"
//!     param 1 name="conn" type="&mut Conn"
//! }
//! each "method" public=#true { avoids "u32" "(*" }
//! ```
//!
//! Join declaration kinds with `|` or use `*` for all kinds. Filter with `name`, `not`, `attribute`
//! or `public`. Only the outermost `each` accepts `path`. The check skips tests.
//!
//! - `name` checks patterns, `case` and a maximum word count set by `words`. Use `*` for any text,
//!   `|` for alternatives and `{file.pascal}` for the file stem in `PascalCase`.
//! - `param 1` checks the first explicit parameter. `params max=3` allows up to three, excluding
//!   the receiver. `returns` matches a return type. `avoids` forbids matching parameter or return
//!   types.
//! - `lines max=50` caps length. `attribute` requires an attribute. `public #true` requires public
//!   visibility.
//! - Nest `each` to check members individually. `has` counts matching members with inclusive `min`
//!   and `max` bounds. Without bounds, it requires at least one match.
//! - In `name=` and `not=` filters, `{name}` is the parent's name for nested `each` and `has`.
//!   The outermost `each` uses the candidate's own name.

mod expect;
mod name;
mod param;
mod requirement;
mod select;
mod template;

use requirement::Requirement;
use sdk::{Context, Filter, Verdict, declaration::Kind};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let requirement = Requirement::read(setting, area, repository)?;
    let filter = Filter::from(requirement.select.path.clone());
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        for kind in Kind::ALL.iter().filter(|kind| requirement.counts(**kind)) {
            repository.code(path).says_each(*kind)?;
        }
        let declarations = repository.code(path).declarations();
        for declaration in &declarations {
            let file = &declarations[0].symbol.name;
            requirement.look(repository, (file, declaration), None, &mut found);
        }
    }
    Ok(found)
}

sdk::rule!(check);
