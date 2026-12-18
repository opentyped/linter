//! What the spec leaves unsaid of its layers, a line each: `api (arch.spec:18)`.

use arch::locate;
use graph::Graph;
use spec::{Chain, Files, Layer, Spec};

use crate::chains;

/// Each layer of `spec` that does not `describe` what it is, or of which neither it nor one around it says how
/// general it is.
pub(super) fn undescribed(spec: &Spec) -> Vec<String> {
    select(spec, |layer, _| layer.description().is_none() || layer.level().is_none())
}

/// Each layer of `spec` with no check written in it, nor in a layer inside it.
pub(super) fn unchecked(spec: &Spec) -> Vec<String> {
    let checked = |chain: &Chain| {
        spec.checks().iter().any(|check| check.chain().names().starts_with(chain.names()))
    };
    select(spec, |_, chain| !checked(chain))
}

/// Each path of a layer of `spec` that no file of `graph` is in: `idle nowhere/* (arch.spec:23)`.
pub(super) fn unmatched(spec: &Spec, graph: &Graph) -> Vec<String> {
    let (layers, files) = (spec.layers(), graph.files.iter().map(locate).collect::<Files>());
    let line = |unmatched: spec::Unmatched| {
        let layer = layers.get(&unmatched.layer)?;
        Some(format!("{} {} ({})", layer.name(), unmatched.pattern, layer.line()))
    };
    layers.unmatched(&files).into_iter().filter_map(line).collect()
}

/// Each layer of `spec` that `holds`, outermost first, as its chain names it, with its line.
fn select(spec: &Spec, holds: impl Fn(&Layer, &Chain) -> bool) -> Vec<String> {
    let line = |(chain, layer): (Chain, &Layer)| {
        holds(layer, &chain).then(|| format!("{chain} ({})", layer.line()))
    };
    chains::of_layers(spec.layers()).filter_map(line).collect()
}
