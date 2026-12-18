use std::mem;

/// The words of `name`, in lower case. Digits stay with the letters before them.
#[must_use]
pub fn words(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let (mut words, mut word) = (Vec::new(), String::new());
    for (at, letter) in letters.iter().enumerate() {
        if !letter.is_alphanumeric() || begins(&letters, at) {
            words.push(mem::take(&mut word));
        }
        if letter.is_alphanumeric() {
            word.extend(letter.to_lowercase());
        }
    }
    words.push(word);
    words.retain(|word| !word.is_empty());
    words
}

/// Whether the letter at `at` is a capital that begins a word: `twoWords`, and the last capital of
/// `HTTPServer`.
fn begins(letters: &[char], at: usize) -> bool {
    let before = at.checked_sub(1).map(|before| letters[before]);
    let last = letters.get(at + 1).is_some_and(|after| after.is_lowercase());
    letters[at].is_uppercase() && (!before.is_some_and(char::is_uppercase) || last)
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
        assert!(words("_").is_empty());
    }
}
