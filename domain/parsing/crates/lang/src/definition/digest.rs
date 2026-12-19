//! A digest as a definition writes it.

use hash::Sha256;
use serde::{Deserialize, Deserializer, de};

/// A module's digest as a person writes it in a definition: 64 hex digits in either case, read by `Sha256`'s
/// `FromStr`, and refused when misspelt. `Sha256`'s own `Deserialize` takes lower case only, as a tool writes it.
pub(crate) fn written<'de, D: Deserializer<'de>, T: From<Sha256>>(
    deserializer: D,
) -> Result<T, D::Error> {
    let text = String::deserialize(deserializer)?;
    text.parse::<Sha256>().map(T::from).map_err(de::Error::custom)
}
