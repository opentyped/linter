//! What an argument of a question is where it is not given.

/// How many are given of a ranking: of what a question is about, or of what is like something.
pub(super) const fn ranking() -> u32 {
    12
}

/// How many of what is called by a name are listed.
pub(super) const fn matches() -> u32 {
    30
}

/// By how many uses a change is followed.
pub(super) const fn depth() -> u32 {
    3
}

/// Who notes, by a tool: a command line says `me`.
pub(super) fn author() -> String {
    "an agent".to_owned()
}

/// Where: the directory who asks is in.
pub(super) fn within() -> String {
    ".".to_owned()
}
