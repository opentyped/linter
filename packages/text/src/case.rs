use serde::{Deserialize, Deserializer, de};
use strum::EnumString;

use crate::words;

/// How the words of a name are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumString)]
#[strum(serialize_all = "lowercase", parse_err_ty = String, parse_err_fn = unknown)]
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

fn unknown(text: &str) -> String {
    format!("unknown case `{text}`: snake, kebab, camel, pascal or upper")
}

/// It as its name is written: `"snake"`.
impl<'de> Deserialize<'de> for Case {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}

impl Case {
    /// `name` written in this case.
    #[must_use]
    pub fn of(self, name: &str) -> String {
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
    pub fn is(self, name: &str) -> bool {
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

/// `word` with its first letter a capital: `1h` stays `1h`.
fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// Whether `letter` may be in a name: a letter, a digit or `_`.
#[must_use]
pub fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_holds_names() {
        assert_eq!(Case::Pascal.of("wallet_index"), "WalletIndex");
        assert_eq!(Case::Camel.of("wallet-index"), "walletIndex");
        assert!(Case::Snake.is("wallet_index") && !Case::Snake.is("walletIndex"));
        assert!(Case::Pascal.is("Wallet") && !Case::Pascal.is("wallet"));
    }

    #[test]
    fn is_read_by_its_name() {
        use serde::de::{IntoDeserializer, value::Error};

        let read =
            |text: &str| Case::deserialize(IntoDeserializer::<Error>::into_deserializer(text));
        assert_eq!(read("kebab"), Ok(Case::Kebab));
        let told = read("title").map_err(|error| error.to_string());
        assert_eq!(told, Err(unknown("title")));
    }
}
