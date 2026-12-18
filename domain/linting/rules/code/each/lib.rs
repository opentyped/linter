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

mod each;
mod expect;
mod pattern;
mod select;

use each::Each;
use sdk::{
    Filter, Place, Programs, Repository, Setting, Verdict, declaration::Kind, filter::Selection,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let each = Each::read(setting, place, repository)?;
    let Selection { paths, findings: mut found } =
        Filter::from(each.select.path.clone()).select(&place.code);
    for path in &paths {
        for kind in Kind::ALL.iter().filter(|kind| each.counts(**kind)) {
            repository.code(path).says_each(*kind)?;
        }
        let declarations = repository.code(path).declarations();
        for declaration in &declarations {
            each.look(repository, (&declarations[0].symbol.name, declaration), &mut found);
        }
    }
    Ok(found)
}

sdk::rule!(check);
