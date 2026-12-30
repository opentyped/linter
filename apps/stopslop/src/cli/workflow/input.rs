//! Decode the same submission body that an agent sends over HTTP.
use anyhow::{Context as _, Result};
use clap::Args;
use error::Error;
use serde::de::DeserializeOwned;
use std::{io::stdin, path::PathBuf};

#[derive(Args)]
pub(super) struct Input {
    /// JSON command file (up to 2 MiB). Use - or omit the path to read stdin.
    #[arg(default_value = "-")]
    file: PathBuf,
}

impl Input {
    pub(super) fn read<T: DeserializeOwned + utoipa::PartialSchema>(&self) -> Result<T> {
        let bytes =
            io::read_input(&self.file, stdin().lock(), 2 * 1024 * 1024).map_err(
                |why| match why {
                    io::InputError::Open(cause) => {
                        Error::invalid_argument("cannot open JSON command file")
                            .at("file")
                            .caused_by(cause)
                    }
                    io::InputError::Read(cause) => {
                        Error::invalid_argument("cannot read JSON command")
                            .at("body")
                            .caused_by(cause)
                    }
                    io::InputError::Limit => {
                        Error::invalid_argument("workflow input exceeds 2 MiB").at("body")
                    }
                },
            )?;
        let body = serde_json::from_slice(&bytes)
            .context(Error::invalid_argument("provide workflow input as JSON").at("body"))?;
        Ok(toolbox::decode_body(&body)?)
    }
}
