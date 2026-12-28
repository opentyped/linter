//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```

use sdk::{Context, Finding, Path, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let depth = area.layer.depth();
    let lost = area.sources.iter().filter(|path| repository.file(path).instances.len() <= depth);
    let tell = |path: &Path| {
        let found = Finding::at(path, None, "is in no layer");
        found.hint("move it into a layer, or name its layer in stopslop.spec")
    };
    Ok(lost.map(tell).collect())
}

sdk::rule!(check);
