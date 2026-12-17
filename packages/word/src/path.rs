//! Paths as text: from a root, with `/` whatever the system has, and nothing is asked of the disk.

use std::iter::successors;

/// The directory `path` is in: the root, which is empty, has none above it.
#[must_use]
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// The directories `path` is in, the nearest first.
pub fn above(path: &str) -> impl Iterator<Item = &str> {
    successors(Some(parent(path)), |one| (!one.is_empty()).then(|| parent(one)))
}

/// Whether `path` is `directory` or in it.
#[must_use]
pub fn within(directory: &str, path: &str) -> bool {
    let rest = path.strip_prefix(directory);
    directory.is_empty() || rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `parts` below `base`.
#[must_use]
pub fn join(base: &str, parts: &[String]) -> String {
    let base = Some(base).filter(|base| !base.is_empty());
    base.into_iter().chain(parts.iter().map(String::as_str)).collect::<Vec<_>>().join("/")
}

/// `path` from `directory`, its `.` and `..` followed: out of the project too, where nothing is.
#[must_use]
pub fn along(directory: &str, path: &str) -> String {
    let mut parts: Vec<&str> = directory.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/').filter(|part| !matches!(*part, "" | ".")) {
        if part == ".." && parts.last().is_some_and(|last| *last != "..") {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}

/// Whether `text` is `name`, or something in it.
#[must_use]
pub fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}

#[cfg(test)]
mod tests {
    use super::{along, starts, within};

    #[test]
    fn a_path_is_followed() {
        assert_eq!(along("a/b", "../c/./d"), "a/c/d");
        assert_eq!(along("a", "../../b"), "../b");
        assert!(within("a", "a/b") && within("", "b") && !within("a", "ab"));
        assert!(starts("a::b", "a", "::") && !starts("ab", "a", "::"));
    }
}
