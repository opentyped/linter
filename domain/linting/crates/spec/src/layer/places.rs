use super::{file::File, files::Files, instance::Instance};

/// Where each of some files is in the layers: the instances it is in, outermost first, by its path.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// Each file as layers see it, sorted by path.
    files: Files,
    /// The instances each is in, outermost first, in the order of `files`.
    instances: Vec<Vec<Instance>>,
}

impl Places {
    /// The instances the file at `path` is in, outermost first; nothing when it is none of these files.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&[Instance]> {
        self.at(path).map(|at| self.instances[at].as_slice())
    }

    /// The file at `path`, as layers see it; nothing when it is none of these.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&File> {
        self.at(path).map(|at| &self.files.0[at])
    }

    /// The files, as layers see them.
    #[must_use]
    pub fn files(&self) -> &Files {
        &self.files
    }

    /// Where the file at `path` is among the files.
    fn at(&self, path: &str) -> Option<usize> {
        self.files.0.binary_search_by(|file| file.path().as_str().cmp(path)).ok()
    }
}

/// Of each file, the instances it is in.
impl FromIterator<(File, Vec<Instance>)> for Places {
    fn from_iter<T: IntoIterator<Item = (File, Vec<Instance>)>>(iter: T) -> Self {
        let mut placed: Vec<(File, Vec<Instance>)> = iter.into_iter().collect();
        placed.sort_by(|(one, _), (other, _)| one.path().cmp(other.path()));
        let (files, instances): (Vec<File>, _) = placed.into_iter().unzip();
        Self { files: Files(files), instances }
    }
}
