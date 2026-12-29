use std::{iter::once, slice::Iter};

use crate::{
    layer::{Chain, Claim, File, Files, Instance, Layer, Overlap, Vacancy},
    path::Path,
};

/// Layers beside each other, in the order written.
#[derive(Clone, Copy, Debug)]
pub struct Layers<'a>(pub(crate) &'a [Layer]);

impl<'a> Layers<'a> {
    /// The one of `chain`, at any depth.
    #[must_use]
    pub fn get(self, chain: &Chain) -> Option<&'a Layer> {
        let (mut found, mut layers) = (None, self.0);
        for name in chain.names() {
            let layer = layers.iter().find(|layer| layer.name() == name)?;
            (found, layers) = (Some(layer), layer.inner());
        }
        found
    }

    /// Those that claim `file`, in the order written, each with its claim.
    fn claims(self, file: &File) -> impl Iterator<Item = (&'a Layer, Claim)> {
        self.0.iter().filter_map(|layer| Some((layer, layer.claim(file)?)))
    }

    /// The instances of layers `file` is in, the outermost first. Those beside each other are tried in the order
    /// written, and the first that claims it holds it; those inside it are tried on its path below the instance.
    #[must_use]
    pub fn place(self, file: &File) -> Vec<Instance> {
        self.place_below(file, &Chain::default(), &Path::default())
    }

    /// The same, of these layers inside those of `around`, whose instance is at `base`.
    fn place_below(self, file: &File, around: &Chain, base: &Path) -> Vec<Instance> {
        let Some((layer, claim)) = self.claims(file).next() else { return Vec::new() };
        let instance = Instance {
            around: around.clone(),
            layer: layer.name().clone(),
            path: base.join(&claim.path),
            wildcard: !layer.globs().names(&claim.tried),
            level: layer.level(),
        };
        let inner = file.within(&claim).map(|below| {
            Self(layer.inner()).place_below(&below, &instance.chain(), &instance.path)
        });
        once(instance).chain(inner.into_iter().flatten()).collect()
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
        let mut claims = self.claims(file);
        let (first, claim) = claims.next()?;
        let chain = around.plus(first.name());
        if let Some((second, _)) = claims.next() {
            return Some((chain, around.plus(second.name())));
        }
        Self(first.inner()).overlap(&file.within(&claim)?, &chain)
    }

    /// The paths of these layers, and of those inside them, that claim none of `files`. Each layer is taken as if it
    /// were alone: what one before it holds counts. Inside a layer only the files it claims count, below their
    /// instances; inside one that claims none, nothing is told.
    #[must_use]
    pub fn vacancies(self, files: &Files) -> Vec<Vacancy<'a>> {
        self.vacancies_in(files, &Chain::default())
    }

    /// The same, of these layers inside those of `around`.
    fn vacancies_in(self, files: &Files, around: &Chain) -> Vec<Vacancy<'a>> {
        let mut all = Vec::new();
        for layer in self.0 {
            let chain = around.plus(layer.name());
            let vacant = layer.globs().into_iter().filter(|glob| !files.matched_by(glob));
            all.extend(vacant.map(|glob| Vacancy { layer: chain.clone(), glob }));
            let claims: Vec<_> =
                files.into_iter().filter_map(|file| Some((file, layer.claim(file)?))).collect();
            if !claims.is_empty() {
                let below: Files =
                    claims.iter().filter_map(|(file, claim)| file.within(claim)).collect();
                all.extend(Self(layer.inner()).vacancies_in(&below, &chain));
            }
        }
        all
    }

    /// The layers inside the one of `chain`, at every depth, named from there: each followed by those inside it.
    /// All of them for the top, and none for a chain that is not there.
    #[must_use]
    pub fn inside(self, chain: &Chain) -> Vec<Chain> {
        let layers = if chain.is_top() {
            Some(self)
        } else {
            self.get(chain).map(|layer| Self(layer.inner()))
        };
        let all = layers.map(Self::all).unwrap_or_default();
        all.into_iter().map(|(chain, _)| chain).collect()
    }

    /// Every layer, each with its chain from here and followed by those inside it.
    #[must_use]
    pub fn all(self) -> Vec<(Chain, &'a Layer)> {
        self.all_in(&Chain::default())
    }

    /// The same, of these layers inside those of `around`.
    fn all_in(self, around: &Chain) -> Vec<(Chain, &'a Layer)> {
        let each = |layer: &'a Layer| {
            let chain = around.plus(layer.name());
            let inside = Self(layer.inner()).all_in(&chain);
            once((chain, layer)).chain(inside).collect::<Vec<_>>()
        };
        self.0.iter().flat_map(each).collect()
    }
}

impl<'a> IntoIterator for Layers<'a> {
    type Item = &'a Layer;
    type IntoIter = Iter<'a, Layer>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
