use anyhow::Result;
use download::Cache;

use super::Download;

/// What a model is: its name, and the three files it is read from.
#[derive(Debug)]
pub(crate) struct Definition {
    /// What it is called.
    pub(crate) name: &'static str,
    /// The vectors of its pieces.
    pub(crate) weights: Download,
    /// How a text is cut into pieces: its tokenizer.
    pub(crate) tokenizer: Download,
    /// How the two are used.
    pub(crate) config: Download,
}

impl Definition {
    /// The one that is used: no other is offered. It is potion-code-16M, of 64 MB, under MIT
    /// (<https://huggingface.co/minishlab/potion-code-16M>): it has a vector for each piece of a word, and what a
    /// text means is the mean of its own, so that it reads ten thousand declarations in a second.
    ///
    /// # Errors
    ///
    /// When a digest of it is no SHA-256: a test reads it, so none ships.
    pub(crate) fn potion() -> Result<Self> {
        Ok(Self {
            name: "potion",
            weights: Download::new(
                "https://huggingface.co/minishlab/potion-code-16M/resolve/1b0ff71095656b23306542bbad34a09109673720/model.safetensors",
                "ca6159081a6e96cebe4ad878e5e8437bfccc761e8db16223370149cd2faa6c0b",
            )?,
            tokenizer: Download::new(
                "https://huggingface.co/minishlab/potion-code-16M/resolve/1b0ff71095656b23306542bbad34a09109673720/tokenizer.json",
                "8e84217af15e70e8127c855435fc3d8a4cd91d7bbe686f72e75f188118ec78ae",
            )?,
            config: Download::new(
                "https://huggingface.co/minishlab/potion-code-16M/resolve/1b0ff71095656b23306542bbad34a09109673720/config.json",
                "edf07552b5d768d556ded176d19f3a34f25360548de3a246d226ce8e28647914",
            )?,
        })
    }

    /// Whether all its files are in `cache`: then it can be read without fetching anything.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        [&self.weights, &self.tokenizer, &self.config]
            .iter()
            .all(|download| download.is_kept(cache))
    }
}

#[cfg(test)]
mod tests {
    use super::Definition;

    /// Each digest of the model offered is a SHA-256: one misspelt is found here, not when it is downloaded.
    #[test]
    fn potion_is_written_right() -> anyhow::Result<()> {
        assert_eq!(Definition::potion()?.name, "potion");
        Ok(())
    }
}
