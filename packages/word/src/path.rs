//! Names with the separator of their language: `serde::de`, `java.util`, `@acme/wallet/lib`.

/// Whether `text` is `name`, or something in it.
#[must_use]
pub fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}

#[cfg(test)]
mod tests {
    use super::starts;

    #[test]
    fn a_name_is_in_itself_and_its_outer() {
        assert!(starts("a::b", "a", "::") && !starts("ab", "a", "::"));
    }
}
