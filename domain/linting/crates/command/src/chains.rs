//! Chains of layers, the outermost first: of the layers a file is in, and of all a spec has.

use spec::{Chain, Layer, Layers, Place};

/// The chain of each of `places`, the layers a file is in, outermost first: of its layer and those around it.
pub(crate) fn of_places(places: &[Place]) -> impl Iterator<Item = Chain> + '_ {
    places.iter().scan(Chain::default(), |chain, place| {
        *chain = chain.plus(&place.layer);
        Some(chain.clone())
    })
}

/// Each of `layers` with its chain, those inside it right after it.
pub(crate) fn of_layers(layers: Layers<'_>) -> impl Iterator<Item = (Chain, &Layer)> {
    let with_layer = move |chain: Chain| {
        let layer = layers.get(&chain)?;
        Some((chain, layer))
    };
    layers.inside(&Chain::default()).into_iter().filter_map(with_layer)
}
