/// A path, `/` between its steps, from the directory of the file that says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path(String);

impl From<&str> for Path {
    fn from(path: &str) -> Self {
        Self(path.to_owned())
    }
}

impl From<String> for Path {
    fn from(path: String) -> Self {
        Self(path)
    }
}

impl From<Path> for String {
    fn from(path: Path) -> Self {
        path.0
    }
}
