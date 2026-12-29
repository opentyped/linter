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
    /// Source code and identifiers. Keep the existing vector cache key.
    pub(crate) fn potion() -> Result<Self> {
        Self::pinned(
            "potion",
            "potion-code-16M/resolve/1b0ff71095656b23306542bbad34a09109673720",
            [
                "ca6159081a6e96cebe4ad878e5e8437bfccc761e8db16223370149cd2faa6c0b",
                "8e84217af15e70e8127c855435fc3d8a4cd91d7bbe686f72e75f188118ec78ae",
                "edf07552b5d768d556ded176d19f3a34f25360548de3a246d226ce8e28647914",
            ],
        )
    }

    /// Questions about documents, annotations and guidance.
    pub(crate) fn prose() -> Result<Self> {
        Self::pinned(
            "potion-base-8M",
            "potion-base-8M/resolve/bf8b056651a2c21b8d2565580b8569da283cab23",
            [
                "f65d0f325faadc1e121c319e2faa41170d3fa07d8c89abd48ca5358d9a223de2",
                "e67e803f624fb4d67dea1c730d06e1067e1b14d830e2c2202569e3ef0f70bb50",
                "2a6ac0e9aaa356a68a5688070db78fc3a464fefe85d2f06a1905ce3718687553",
            ],
        )
    }

    fn pinned(
        name: &'static str,
        revision: &str,
        [weights, tokenizer, config]: [&str; 3],
    ) -> Result<Self> {
        let part = |file: &str, digest| {
            Download::new(format!("https://huggingface.co/minishlab/{revision}/{file}"), digest)
        };
        Ok(Self {
            name,
            weights: part("model.safetensors", weights)?,
            tokenizer: part("tokenizer.json", tokenizer)?,
            config: part("config.json", config)?,
        })
    }

    pub(crate) fn install(&self, cache: &Cache) -> Result<()> {
        for part in self.parts() {
            part.fetch(cache)?;
        }
        Ok(())
    }

    fn parts(&self) -> [&Download; 3] {
        [&self.weights, &self.tokenizer, &self.config]
    }

    /// Whether all its files are in `cache`: then it can be read without fetching anything.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        self.parts().iter().all(|download| download.is_kept(cache))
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
