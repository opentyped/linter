/// What `path` is below `directory`, by their text: `b/c` of `a/b/c` below `a`, and all of it below the root, the
/// empty path; nothing when it is not inside `directory`, or is it.
#[must_use]
pub fn below<'a>(path: &'a str, directory: &str) -> Option<&'a str> {
    if directory.is_empty() {
        return Some(path);
    }
    path.strip_prefix(directory)?.strip_prefix('/')
}

#[cfg(test)]
mod tests {
    use super::below;

    #[test]
    fn a_path_is_below_the_directories_it_is_in() {
        assert_eq!(below("app/src/lib.rs", "app"), Some("src/lib.rs"));
        assert_eq!(below("app/src/lib.rs", ""), Some("app/src/lib.rs"));
        assert_eq!((below("app/src/lib.rs", "ap"), below("app", "app")), (None, None));
    }
}
