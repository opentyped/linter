//! What the spec leaves unsaid of its layers, a line each: `api (arch.spec:18)`.

use host::Layout;
use spec::{
    Layer, Spec,
    layer::{Chain, Vacancy},
};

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

/// Each path of a layer of `spec` that no file of `layout` is in: `idle nowhere/* (arch.spec:23)`.
pub(super) fn vacancies(spec: &Spec, layout: &Layout) -> Vec<String> {
    let layers = spec.layers();
    let line = |Vacancy { layer, glob }: Vacancy| {
        let layer = layers.get(&layer)?;
        Some(format!("{} {glob} ({})", layer.name(), layer.line()))
    };
    layers.vacancies(layout.files()).into_iter().filter_map(line).collect()
}

/// Each layer of `spec` that `holds`, outermost first, as its chain names it, with its line.
fn select(spec: &Spec, holds: impl Fn(&Layer, &Chain) -> bool) -> Vec<String> {
    let line = |(chain, layer): (Chain, &Layer)| {
        holds(layer, &chain).then(|| format!("{chain} ({})", layer.line()))
    };
    spec.layers().all().into_iter().filter_map(line).collect()
}
