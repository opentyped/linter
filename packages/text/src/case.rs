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

/// It as its name is written: `"snake"`.
impl<'de> Deserialize<'de> for Case {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}

impl Case {
    /// `name` written in this case: `wallet_index` written Pascal is `WalletIndex`.
    #[must_use]
    pub fn write(self, name: &str) -> String {
        let words = words(name);
        match self {
            Self::Snake => words.join("_"),
            Self::Kebab => words.join("-"),
            Self::Upper => words.join("_").to_uppercase(),
            Self::Pascal => words.iter().map(|word| capital(word)).collect(),
            Self::Camel => {
                let rest = words.iter().skip(1).map(|word| capital(word));
                words.first().cloned().into_iter().chain(rest).collect()
            }
        }
    }

    /// Whether `name` is in this case. One word in capitals (`HTTP`, `T`) is Pascal.
    #[must_use]
    pub fn holds(self, name: &str) -> bool {
        // Only `mark` beside letters and digits, and no letter `wrong`.
        let only = |mark: char, wrong: fn(char) -> bool| {
            name.chars().all(|c| c == mark || (c.is_alphanumeric() && !wrong(c)))
        };
        let plain = name.chars().all(char::is_alphanumeric);
        let first = name.chars().find(|c| c.is_alphabetic());
        match self {
            Self::Snake => only('_', char::is_uppercase),
            Self::Kebab => only('-', char::is_uppercase),
            Self::Upper => only('_', char::is_lowercase),
            Self::Camel => plain && first.is_none_or(char::is_lowercase),
            Self::Pascal => plain && first.is_none_or(char::is_uppercase),
        }
    }
}

/// A name a spec gives a case, and none is called so.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownCase {
    given: String,
}

impl UnknownCase {
    fn new(given: &str) -> Self {
        Self { given: given.to_owned() }
    }
}

/// It, and the five there are: ``unknown case `title`: snake, kebab, camel, pascal or upper``.
impl fmt::Display for UnknownCase {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (last, first) = Case::VARIANTS.split_last().ok_or(fmt::Error)?;
        write!(f, "unknown case `{}`: {} or {last}", self.given, first.join(", "))
    }
}

/// `word` with its first letter a capital: `1h` stays `1h`.
fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_holds_names() {
        assert_eq!(Case::Pascal.write("wallet_index"), "WalletIndex");
        assert_eq!(Case::Camel.write("wallet-index"), "walletIndex");
        assert_eq!(Case::Upper.write("HTTPServer"), "HTTP_SERVER");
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
