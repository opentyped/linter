//! List missing descriptions, unchecked layers and unused paths in source order.

use std::collections::HashSet;

use spec::{
    Spec,
    layer::{Places, Vacancy},
};

use super::section::Section;

pub(super) fn sections(spec: &Spec, places: &Places) -> [Section; 3] {
    // A check in a nested layer also counts for each of its enclosing layers.
    let mut checked = HashSet::new();
    for check in spec.checks() {
        let names = check.chain().names();
        checked.extend((1..=names.len()).map(|n| &names[..n]));
    }
    let mut undescribed = Vec::new();
    let mut unchecked = Vec::new();
    for (chain, layer) in spec.layers().all() {
        let line = || format!("{chain} ({})", layer.line());
        if layer.description().is_none() || layer.level().is_none() {
            undescribed.push(line());
        }
        if !checked.contains(chain.names()) {
            unchecked.push(line());
        }
    }
    [
        Section::new("layers that do not `describe` what they are, or how general", undescribed),
        Section::new("layers with no rule of their own", unchecked),
        Section::new("layers where no file is", vacancies(spec, places)),
    ]
}

fn vacancies(spec: &Spec, places: &Places) -> Vec<String> {
    let layers = spec.layers();
    let line = |Vacancy { layer, glob }: Vacancy| {
        let layer = layers.get(&layer)?;
        Some(format!("{} {glob} ({})", layer.name(), layer.line()))
    };
    layers.vacancies(places.files()).into_iter().filter_map(line).collect()
}
