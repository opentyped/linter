//! How alike texts are in what they mean, by a model that is a file: a vector for each piece of a
//! word, and no more to run than their mean. It is a ranking, and nothing is judged by it.

use anyhow::Result;
use model2vec_rs::model::StaticModel;
use store::Encoder;

use crate::definition::{Definition, Part};

/// How many texts are read together.
const TOGETHER: usize = 64;

/// A model, read.
pub(crate) struct Model {
    /// What it is called.
    name: String,
    model: StaticModel,
}

impl Model {
    /// The one `definition` describes, whose parts `fetch` gets.
    ///
    /// # Errors
    ///
    /// When a part is not to be had, or is not of such a model.
    pub(crate) fn new(
        definition: &Definition,
        fetch: impl Fn(&Part) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        let Definition { name, weights, words, config } = definition;
        let model =
            StaticModel::from_bytes(fetch(words)?, fetch(weights)?, fetch(config)?, Some(true))?;
        Ok(Self { name: name.clone(), model })
    }
}

impl Encoder for Model {
    fn name(&self) -> &str {
        &self.name
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.model.encode_with_args(texts, None, TOGETHER, None)
    }
}
