//! Which of the files of the code are read.

/// The files of the code, split into those that are read and those that are left out, each in
/// the order given.
#[derive(Debug, Default)]
pub struct Selection {
    /// Those that are read.
    pub read: Vec<String>,
    /// Those that are left out.
    pub left_out: Vec<String>,
}

impl Selection {
    /// `paths`, with those that `leaves` holds left out.
    pub fn split(paths: Vec<String>, leaves: impl Fn(&str) -> bool) -> Self {
        let (left_out, read) = paths.into_iter().partition(|path| leaves(path));
        Self { read, left_out }
    }
}
