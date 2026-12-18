//! What makes a vector of a text: alike ones for what means the same.

/// One, a model of meaning.
pub trait Encoder {
    /// What it is called: vectors of another are no use.
    fn name(&self) -> &str;

    /// One for each of `texts`.
    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>>;
}
