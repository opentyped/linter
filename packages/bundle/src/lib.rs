//! Many small text files in one: each after a line `-- its/path --`.

/// The path and the text of each file in `text`, in order. What is before the first is nothing's.
#[must_use]
pub fn files(text: &str) -> Vec<(&str, String)> {
    let mut files: Vec<(&str, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        let path = line.trim_end().strip_prefix("-- ").and_then(|line| line.strip_suffix(" --"));
        match (path, files.last_mut()) {
            (Some(path), _) => files.push((path, String::new())),
            (None, Some((_, text))) => text.push_str(line),
            (None, None) => {}
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::files;

    #[test]
    fn takes_them_apart() {
        let text = "about\n-- a b/c.txt --\none\n\n-- empty --\n-- d --\n--x\n";
        let expected = [("a b/c.txt", "one\n\n"), ("empty", ""), ("d", "--x\n")]
            .map(|(path, text)| (path, text.to_owned()));
        assert_eq!(files(text), expected);
    }
}
