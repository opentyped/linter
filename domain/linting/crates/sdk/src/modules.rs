use path::Glob;

use crate::{File, Finding, Path, Refusal};

/// The modules path globs name: each directory or file one of them matches, with all that is in it, as a layer's
/// path names its instances. A file its language has be one with the directory of its stem is one module with it.
#[derive(Clone, Debug)]
pub struct Modules(Vec<Glob>);

impl Modules {
    /// The module `file` is, or is in: nothing when no glob names one.
    #[must_use]
    pub fn of(&self, file: &File) -> Option<Path> {
        let named =
            |(tried, _): &(Path, Path)| self.0.iter().any(|glob| glob.matches(tried.text()));
        file.claims().into_iter().find(named).map(|(_, module)| module)
    }

    /// What is wrong with the spec: each glob that names no module of `files`, in the order written.
    #[must_use]
    pub fn faults(&self, files: &[File]) -> Vec<Finding> {
        let tried: Vec<Path> =
            files.iter().flat_map(File::claims).map(|(tried, _)| tried).collect();
        let unmatched =
            self.0.iter().filter(|glob| !tried.iter().any(|path| glob.matches(path.text())));
        unmatched.map(|glob| Finding::unmatched(glob.as_str())).collect()
    }
}

/// Its globs, as written; the first that is no path is refused.
impl TryFrom<Vec<String>> for Modules {
    type Error = Refusal;

    fn try_from(globs: Vec<String>) -> Result<Self, Refusal> {
        let read = |text: &String| crate::path::parse_glob(text).map_err(Refusal::from);
        globs.iter().map(read).collect::<Result<_, _>>().map(Self)
    }
}
