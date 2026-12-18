use std::{iter::once, slice::Iter};

use crate::{
    chain::Chain, file::File, files::Files, layer::Layer, name::Name, overlap::Overlap, path::Path,
    place::Place, unmatched::Unmatched,
};

/// Layers beside each other, in the order written.
#[derive(Clone, Copy, Debug)]
pub struct Layers<'a>(&'a [Layer]);

impl<'a> Layers<'a> {
    /// The one called `name`.
    #[must_use]
    pub fn find(self, name: &Name) -> Option<&'a Layer> {
        self.0.iter().find(|layer| layer.name() == name)
    }

    /// The one of `chain`, at any depth.
    #[must_use]
    pub fn get(self, chain: &Chain) -> Option<&'a Layer> {
        let (last, around) = chain.names().split_last()?;
        let layers =
            around.iter().try_fold(self, |layers, name| Some(Self(layers.find(name)?.inner())))?;
        layers.find(last)
    }

    /// The layers `file` is in, the outermost first. Those beside each other are tried in the order written, and
    /// the first that claims it holds it; those inside it are tried on its path below the instance.
    #[must_use]
    pub fn place(self, file: &File) -> Vec<Place> {
        self.place_below(file, &Path::default())
    }

    fn place_below(self, file: &File, base: &Path) -> Vec<Place> {
        let Some((layer, instance)) =
            self.0.iter().find_map(|layer| Some((layer, layer.claim(file)?)))
        else {
            return Vec::new();
        };
        let place = Place {
            layer: layer.name().clone(),
            instance: base.join(&instance.path),
            level: layer.level(),
        };
        let inner = file
            .within(&instance)
            .map(|below| Self(layer.inner()).place_below(&below, &place.instance));
        once(place).chain(inner.into_iter().flatten()).collect()
    }

    /// For each of `files`, the first two layers beside each other that both claim it, going down the layers that
    /// hold it.
    #[must_use]
    pub fn overlaps(self, files: &Files) -> Vec<Overlap> {
        let overlap = |file: &File| {
            let (first, second) = self.overlap(file, &Chain::default())?;
            Some(Overlap { file: file.path().clone(), first, second })
        };
        files.into_iter().filter_map(overlap).collect()
    }

    fn overlap(self, file: &File, around: &Chain) -> Option<(Chain, Chain)> {
        let mut claims = self.0.iter().filter_map(|layer| Some((layer, layer.claim(file)?)));
        let (first, instance) = claims.next()?;
        let chain = around.plus(first.name());
        if let Some((second, _)) = claims.next() {
            return Some((chain, around.plus(second.name())));
        }
        Self(first.inner()).overlap(&file.within(&instance)?, &chain)
    }

    /// The paths of these layers, and of those inside them, that claim none of `files`. Each layer is taken as if it
    /// were alone: what one before it holds counts. Inside a layer only the files it claims count, below their
    /// instances; inside one that claims none, nothing is told.
    #[must_use]
    pub fn unmatched(self, files: &Files) -> Vec<Unmatched<'a>> {
        self.unmatched_in(files, &Chain::default())
    }

    fn unmatched_in(self, files: &Files, around: &Chain) -> Vec<Unmatched<'a>> {
        let mut all = Vec::new();
        for layer in self.0 {
            let chain = around.plus(layer.name());
            let idle = layer.patterns().into_iter().filter(|pattern| !files.matched_by(pattern));
            all.extend(idle.map(|pattern| Unmatched { layer: chain.clone(), pattern }));
            let claims: Vec<_> =
                files.into_iter().filter_map(|file| Some((file, layer.claim(file)?))).collect();
            if !claims.is_empty() {
                let below: Files =
                    claims.iter().filter_map(|(file, instance)| file.within(instance)).collect();
                all.extend(Self(layer.inner()).unmatched_in(&below, &chain));
            }
        }
        all
    }

    /// The layers inside the one of `chain`, at every depth, named from there: each followed by those inside it.
    /// All of them for the top, and none for a chain that is not there.
    #[must_use]
    pub fn inside(self, chain: &Chain) -> Vec<Chain> {
        let found = chain
            .names()
            .iter()
            .try_fold(self, |layers, name| Some(Self(layers.find(name)?.inner())));
        found.map(|layers| layers.chains(&Chain::default())).unwrap_or_default()
    }

    fn chains(self, around: &Chain) -> Vec<Chain> {
        let each = |layer: &'a Layer| {
            let chain = around.plus(layer.name());
            once(chain.clone()).chain(Self(layer.inner()).chains(&chain)).collect::<Vec<_>>()
        };
        self.0.iter().flat_map(each).collect()
    }
}

impl<'a> From<&'a [Layer]> for Layers<'a> {
    fn from(layers: &'a [Layer]) -> Self {
        Self(layers)
    }
}

impl<'a> IntoIterator for Layers<'a> {
    type Item = &'a Layer;
    type IntoIter = Iter<'a, Layer>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
