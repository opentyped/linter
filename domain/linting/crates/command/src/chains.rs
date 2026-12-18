//! Chains of layers, the outermost first: of all a spec has.

use spec::{Chain, Layer, Layers};

/// Each of `layers` with its chain, those inside it right after it.
pub(crate) fn of_layers(layers: Layers<'_>) -> impl Iterator<Item = (Chain, &Layer)> {
    let with_layer = move |chain: Chain| {
        let layer = layers.get(&chain)?;
        Some((chain, layer))
    };
    layers.inside(&Chain::default()).into_iter().filter_map(with_layer)
}
