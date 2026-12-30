use anyhow::Result;
use download::Cache;

use super::Download;

/// The three files of the pinned code and knowledge model.
#[derive(Debug)]
pub(crate) struct Definition {
    pub(crate) weights: Download,
    pub(crate) tokenizer: Download,
    pub(crate) config: Download,
}

impl Definition {
    pub(crate) fn potion() -> Result<Self> {
        const REVISION: &str = "1b0ff71095656b23306542bbad34a09109673720";
        let part = |file: &str, digest| {
            let url = format!(
                "https://huggingface.co/minishlab/potion-code-16M/resolve/{REVISION}/{file}"
            );
            Download::new(url, digest)
        };
        Ok(Self {
            weights: part(
                "model.safetensors",
                "ca6159081a6e96cebe4ad878e5e8437bfccc761e8db16223370149cd2faa6c0b",
            )?,
            tokenizer: part(
                "tokenizer.json",
                "8e84217af15e70e8127c855435fc3d8a4cd91d7bbe686f72e75f188118ec78ae",
            )?,
            config: part(
                "config.json",
                "edf07552b5d768d556ded176d19f3a34f25360548de3a246d226ce8e28647914",
            )?,
        })
    }

    /// Whether all its files can be read without fetching anything.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        [&self.weights, &self.tokenizer, &self.config].iter().all(|part| part.is_kept(cache))
    }
}
