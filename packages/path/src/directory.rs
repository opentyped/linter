use relative_path::RelativePath;

/// The directory `path` is in: `src` of `src/lib.rs`, and the root, the empty path, of what is in the root and of
/// the root itself.
#[must_use]
pub fn directory(path: &str) -> &str {
    RelativePath::new(path).parent().map_or("", RelativePath::as_str)
}

#[cfg(test)]
mod tests {
    use super::directory;

    #[test]
    fn the_root_is_empty() {
        assert_eq!(directory("app/src/lib.rs"), "app/src");
        assert_eq!((directory("lib.rs"), directory("")), ("", ""));
    }
}
