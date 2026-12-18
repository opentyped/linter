//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```

use sdk::{Finding, Path, Place, Programs, Repository, Setting, Verdict};

fn check(_: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let depth = place.layer.depth();
    let lost = place.sources.iter().filter(|path| repository.file(path).instances.len() <= depth);
    let tell = |path: &Path| {
        let found = Finding::at(path, None, "is in no layer");
        found.hint("move it into a layer, or name its layer in arch.spec")
    };
    Ok(lost.map(tell).collect())
}

sdk::rule!(check);
