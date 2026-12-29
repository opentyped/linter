//! `owned`: require every source file outside tests to belong to a layer.
//!
//! ```kdl
//! owned
//! layer "sdk" "sdk/*" { owned }
//! ```
//!
//! At the top of the spec, any layer qualifies. Inside a layer, each source file must belong to a
//! sublayer. Move uncovered files into an existing layer or update the layer paths in the spec.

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
