use std::{fmt::Display, str::FromStr};

/// A file kept beside the spec, in `stopslop/`: read from its text, and written as it.
pub trait Stored: FromStr<Err = anyhow::Error> + Display {
    /// Its path, from the root of the repository.
    const FILE: &'static str;
}
