//! Names that stand for many: `./icons/*`.

/// Whether `text` is as `name` says, where one `*` is any text: how much of its start that says,
/// and what the `*` is. One without it is all of it, and says the most.
pub(crate) fn fits<'a>(name: &str, text: &'a str) -> Option<(usize, &'a str)> {
    let Some((before, after)) = name.split_once('*') else {
        return (name == text).then_some((usize::MAX, ""));
    };
    let rest = text.strip_prefix(before)?.strip_suffix(after)?;
    Some((before.len(), rest))
}

/// Whether `text` is `name`, or something in it.
pub(crate) fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}
