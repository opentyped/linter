use super::Location;

/// A name a file gives to paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alias {
    /// As `@app/*`: `*` is any text, once.
    pub name: String,
    /// Where what is called so may be, the first that is there counting: `*` is the text the
    /// name's stands for. None when it is nothing of the project.
    pub targets: Vec<Location>,
}
