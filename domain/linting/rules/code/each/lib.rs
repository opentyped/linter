//! `each`: every declaration of a kind looks a certain way.
//!
//! ```kdl
//! each "trait" { has "method" max=10 }
//! each "function" public=#true {
//!     name "get_*|find_*"
//!     param 1 name="conn" type="&mut Conn"
//! }
//! each "method" public=#true { avoids "u32" "(*" }
//! ```

mod expect;
mod name;
mod param;
mod requirement;
mod select;
mod template;

use requirement::Requirement;
use sdk::{Area, Filter, Programs, Repository, Setting, Verdict, declaration::Kind};

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
    let requirement = Requirement::read(setting, area, repository)?;
    let filter = Filter::from(requirement.select.path.clone());
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        for kind in Kind::ALL.iter().filter(|kind| requirement.counts(**kind)) {
            repository.code(path).says_each(*kind)?;
        }
        let declarations = repository.code(path).declarations();
        for declaration in &declarations {
            requirement.look(repository, (&declarations[0].symbol.name, declaration), &mut found);
        }
    }
    Ok(found)
}

sdk::rule!(check);
