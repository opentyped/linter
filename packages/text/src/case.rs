use std::fmt;

use serde::{Deserialize, Deserializer, de};
use strum::{EnumString, VariantNames};

use crate::words;

/// How the words of a name are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumString, VariantNames)]
#[strum(serialize_all = "lowercase", parse_err_ty = UnknownCase, parse_err_fn = UnknownCase::new)]
pub enum Case {
    /// `two_words`
    Snake,
    /// `two-words`
    Kebab,
    /// `twoWords`
    Camel,
    /// `TwoWords`
    Pascal,
    /// `TWO_WORDS`
    Upper,
}

/// Read a lowercase case name such as `"snake"`.
impl<'de> Deserialize<'de> for Case {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}

impl Case {
    /// Convert a name to this case. Pascal turns `wallet_index` into `WalletIndex`.
    #[must_use]
    pub fn write(self, name: &str) -> String {
        let words = words(name);
        match self {
            Self::Snake => words.join("_"),
            Self::Kebab => words.join("-"),
            Self::Upper => words.join("_").to_uppercase(),
            Self::Pascal | Self::Camel => self.join_capitals(words.into_iter()),
        }
    }

    /// Camel keeps the first word lowercase. Pascal capitalizes every word.
    fn join_capitals(self, mut words: impl Iterator<Item = String>) -> String {
        let mut result =
            if self == Self::Camel { words.next().unwrap_or_default() } else { String::new() };
        for word in words {
            let mut letters = word.chars();
            if let Some(first) = letters.next() {
                result.extend(first.to_uppercase());
                result.push_str(letters.as_str());
            }
        }
        result
    }

    /// Whether `name` is in this case. One word in capitals (`HTTP`, `T`) is Pascal.
    #[must_use]
    pub fn holds(self, name: &str) -> bool {
        let only = |mark: char, wrong: fn(char) -> bool| {
            name.chars().all(|c| c == mark || (c.is_alphanumeric() && !wrong(c)))
        };
        let plain = |initial: fn(char) -> bool| {
            name.chars().all(char::is_alphanumeric)
                && name.chars().find(|c| c.is_alphabetic()).is_none_or(initial)
        };
        match self {
            Self::Snake => only('_', char::is_uppercase),
            Self::Kebab => only('-', char::is_uppercase),
            Self::Upper => only('_', char::is_lowercase),
            Self::Camel => plain(char::is_lowercase),
            Self::Pascal => plain(char::is_uppercase),
        }
    }
}

/// A case name in a spec that does not match any variant.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownCase {
    given: String,
}

impl UnknownCase {
    fn new(given: &str) -> Self {
        Self { given: given.to_owned() }
    }
}

/// Include the unrecognized name and all accepted alternatives.
impl fmt::Display for UnknownCase {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (last, first) = Case::VARIANTS.split_last().ok_or(fmt::Error)?;
        write!(f, "unknown case `{}`: {} or {last}", self.given, first.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_holds_names() {
        assert_eq!(Case::Pascal.write("wallet_index"), "WalletIndex");
        assert_eq!(Case::Camel.write("wallet-index"), "walletIndex");
        assert_eq!(Case::Upper.write("HTTPServer"), "HTTP_SERVER");
        assert_eq!(Case::Pascal.write("ßeta_1h"), "SSeta1h");
        assert!(Case::Snake.holds("wallet_index") && !Case::Snake.holds("walletIndex"));
        assert!(Case::Pascal.holds("Wallet") && !Case::Pascal.holds("wallet"));
        assert!(Case::Pascal.holds("HTTP") && Case::Upper.holds("HTTP2"));
    }

    #[test]
    fn is_read_by_its_name() {
        use serde::de::{IntoDeserializer, value::Error};

        let read =
            |text: &str| Case::deserialize(IntoDeserializer::<Error>::into_deserializer(text));
        assert_eq!(read("kebab"), Ok(Case::Kebab));
        let told = read("title").map_err(|error| error.to_string());
        let five = "unknown case `title`: snake, kebab, camel, pascal or upper";
        assert_eq!(told, Err(five.to_owned()));
    }
}
