//! How alike texts are in what they mean, by a model that is a file: a vector for each piece of a
//! word, and no more to run than their mean. It is a ranking, and nothing is judged by it.

use anyhow::Result;
use download::Cache;
use model2vec_rs::model::StaticModel;
use store::Encoder;

use super::{Definition, Download};

/// How many texts are encoded in one call: a batch.
const BATCH: usize = 64;

/// A model, read.
pub(crate) struct Model {
    /// What it is called.
    name: &'static str,
    model: StaticModel,
}

impl Model {
    /// The one `definition` describes, read from its files in `cache`: those that are not there yet are fetched.
    ///
    /// # Errors
    ///
    /// When a file cannot be fetched, or is not of such a model.
    pub(crate) fn fetch(definition: &Definition, cache: &Cache) -> Result<Self> {
        Self::read(definition, |part| part.fetch(cache))
    }

    pub(crate) fn cached(definition: &Definition, cache: &Cache) -> Result<Self> {
        Self::read(definition, |part| part.cached(cache))
    }

    fn read(definition: &Definition, load: impl Fn(&Download) -> Result<Vec<u8>>) -> Result<Self> {
        let Definition { name, weights, tokenizer, config } = definition;
        let (tokenizer, weights, config) = (load(tokenizer)?, load(weights)?, load(config)?);
        let model = StaticModel::from_bytes(tokenizer, weights, config, Some(true))?;
        Ok(Self { name: *name, model })
    }
}

impl Encoder for Model {
    fn name(&self) -> &str {
        self.name
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.model.encode_with_args(texts, None, BATCH, None)
    }
}
