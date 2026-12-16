use anyhow::Result;
use model2vec_rs::model::StaticModel;

use crate::{Definition, Part};

/// How many texts are read together.
const TOGETHER: usize = 64;

/// A model, read.
pub struct Model {
    /// What it is called.
    pub name: String,
    model: StaticModel,
}

impl Model {
    /// The one `definition` describes, whose parts `fetch` gets.
    ///
    /// # Errors
    ///
    /// When a part is not to be had, or is not of such a model.
    pub fn new(definition: &Definition, fetch: impl Fn(&Part) -> Result<Vec<u8>>) -> Result<Self> {
        let Definition { name, weights, words, config, .. } = definition;
        let model =
            StaticModel::from_bytes(fetch(words)?, fetch(weights)?, fetch(config)?, Some(true))?;
        Ok(Self { name: name.clone(), model })
    }

    /// What each of `texts` means, as a vector: the nearer two are, the more alike.
    #[must_use]
    pub fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.model.encode_with_args(texts, None, TOGETHER, None)
    }

    /// How alike `question` and each of `texts` are: 1 means the same.
    #[must_use]
    pub fn alike(&self, question: &str, texts: &[String]) -> Vec<f64> {
        let asked = self.vectors(&[question.to_owned()]).pop().unwrap_or_default();
        let alike = |text: Vec<f32>| text.iter().zip(&asked).map(|(a, b)| f64::from(a * b)).sum();
        self.vectors(texts).into_iter().map(alike).collect()
    }
}
