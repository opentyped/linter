use std::mem;

/// The words of `name`, in lower case. Digits stay with the letters before them.
#[must_use]
pub fn words(name: &str) -> Vec<String> {
    let mut letters = name.chars().peekable();
    let mut previous_upper = false;
    let (mut words, mut word) = (Vec::new(), String::new());
    while let Some(letter) = letters.next() {
        let alphanumeric = letter.is_alphanumeric();
        let upper = letter.is_uppercase();
        // Keep acronyms together. The S in HTTPServer belongs to Server.
        let starts = upper && (!previous_upper || letters.peek().is_some_and(|c| c.is_lowercase()));
        if !word.is_empty() && (!alphanumeric || starts) {
            words.push(mem::take(&mut word));
        }
        if alphanumeric {
            word.extend(letter.to_lowercase());
        }
        previous_upper = upper;
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn a_name_is_cut_into_its_words() {
        assert_eq!(words("HTTPServer"), ["http", "server"]);
        assert_eq!(words("market_candle_1h"), ["market", "candle", "1h"]);
        assert_eq!(words("User2fa"), ["user2fa"]);
        assert_eq!(words("__init__"), ["init"]);
        assert_eq!(words("IOError"), ["io", "error"]);
        assert_eq!(words("utf8String"), ["utf8", "string"]);
        assert_eq!(words("İD---fa"), ["i\u{307}d", "fa"]);
        assert!(words("_").is_empty());
    }
}
