use std::str::FromStr;

/// How the words of a name are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl FromStr for Case {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        Ok(match text {
            "snake" => Self::Snake,
            "kebab" => Self::Kebab,
            "camel" => Self::Camel,
            "pascal" => Self::Pascal,
            "upper" => Self::Upper,
            _ => {
                return Err(format!("unknown case `{text}`: snake, kebab, camel, pascal or upper"));
            }
        })
    }
}

impl Case {
    /// `name` written in this case.
    #[must_use]
    pub fn of(self, name: &str) -> String {
        let words = split(name);
        let capital = |word: &String| {
            let mut letters = word.chars();
            letters
                .next()
                .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
        };
        match self {
            Self::Snake => words.join("_"),
            Self::Kebab => words.join("-"),
            Self::Upper => words.join("_").to_uppercase(),
            Self::Pascal => words.iter().map(capital).collect(),
            Self::Camel => {
                let rest = words.iter().skip(1).map(capital);
                words.first().cloned().into_iter().chain(rest).collect()
            }
        }
    }

    /// Whether `name` is in this case. One word in capitals (`HTTP`, `T`) is Pascal.
    #[must_use]
    pub fn is(self, name: &str) -> bool {
        let letters = || name.chars().filter(|c| c.is_alphabetic());
        let plain = name.chars().all(char::is_alphanumeric);
        let first = letters().next();
        match self {
            Self::Snake => {
                name.chars().all(|c| c == '_' || (c.is_alphanumeric() && !c.is_uppercase()))
            }
            Self::Kebab => {
                name.chars().all(|c| c == '-' || (c.is_alphanumeric() && !c.is_uppercase()))
            }
            Self::Upper => {
                name.chars().all(|c| c == '_' || (c.is_alphanumeric() && !c.is_lowercase()))
            }
            Self::Camel => plain && first.is_none_or(char::is_lowercase),
            Self::Pascal => plain && first.is_none_or(char::is_uppercase),
        }
    }
}

/// The words of `name`, in lower case. Digits stay with the letters before them.
#[must_use]
pub fn split(name: &str) -> Vec<String> {
    let mut spaced = String::with_capacity(name.len() + 4);
    let mut before = ' ';
    let mut letters = name.chars().peekable();
    while let Some(letter) = letters.next() {
        // `twoWords`, and the last capital of `HTTPServer`.
        let last = letters.peek().is_some_and(|after| after.is_lowercase());
        if letter.is_uppercase() && (!before.is_uppercase() || last) {
            spaced.push(' ');
        }
        if letter.is_alphanumeric() {
            spaced.extend(letter.to_lowercase());
        } else {
            spaced.push(' ');
        }
        before = letter;
    }
    spaced.split_whitespace().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_cases() {
        assert_eq!(split("HTTPServer"), ["http", "server"]);
        assert_eq!(split("market_candle_1h"), ["market", "candle", "1h"]);
        assert_eq!(split("User2fa"), ["user2fa"]);
        assert_eq!(Case::Pascal.of("wallet_index"), "WalletIndex");
        assert_eq!(Case::Camel.of("wallet-index"), "walletIndex");
        assert!(Case::Snake.is("wallet_index") && !Case::Snake.is("walletIndex"));
        assert!(Case::Pascal.is("Wallet") && !Case::Pascal.is("wallet"));
    }
}
