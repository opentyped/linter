/// A model of meaning: what makes a vector of a text, alike ones for what means the same.
pub trait Encoder {
    /// What it is called: vectors of another are no use.
    fn name(&self) -> &str;

    /// One for each of `texts`.
    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>>;

    /// Encode a batch, preserving the one-to-one pairing with its inputs.
    ///
    /// # Errors
    /// If the batch count, dimensions or values are invalid.
    fn batch(&self, texts: &[String]) -> anyhow::Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let mut vectors = self.vectors(texts);
        anyhow::ensure!(
            vectors.len() == texts.len(),
            error::Error::internal("unexpected number of search vectors")
        );
        for vector in &mut vectors {
            normalize(vector)?;
        }
        Ok(vectors)
    }
}

/// Zero vectors have no cosine direction. Leave them available for lexical search.
pub(crate) fn normalize(vector: &mut [f32]) -> anyhow::Result<bool> {
    let length = vector.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
    anyhow::ensure!(
        vector.len() == 256 && length.is_finite(),
        error::Error::internal("expected a finite 256-dimensional search vector")
    );
    if length == 0.0 {
        return Ok(false);
    }
    for value in vector {
        *value = (f64::from(*value) / length) as f32;
    }
    Ok(true)
}
