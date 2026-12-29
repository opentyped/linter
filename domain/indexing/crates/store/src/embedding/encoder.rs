/// A model of meaning: what makes a vector of a text, alike ones for what means the same.
pub trait Encoder {
    /// What it is called: vectors of another are no use.
    fn name(&self) -> &str;

    /// One for each of `texts`.
    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>>;

    /// Encode a batch, preserving the one-to-one pairing with its inputs.
    ///
    /// # Errors
    /// If this model supplied a different number of vectors.
    fn batch(&self, texts: &[String]) -> anyhow::Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let vectors = self.vectors(texts);
        anyhow::ensure!(
            vectors.len() == texts.len(),
            error::Error::internal("unexpected number of search vectors")
        );
        Ok(vectors)
    }
}
