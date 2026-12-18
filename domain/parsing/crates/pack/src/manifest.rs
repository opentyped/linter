use crate::module::bindings::opentyped::packages::manifests::{
    Dependency, Manifest, Parent, Purpose, Reach, Replacement, Source, Version, Workspace,
};

impl Dependency {
    /// `package`, published, its version not said, which code calls as it calls itself.
    #[must_use]
    pub fn new(package: &str, line: u32) -> Self {
        Self {
            called: Some(package.to_owned()),
            renamed: false,
            package: package.to_owned(),
            version: Version::Unsaid,
            purpose: None,
            optional: false,
            source: Source::Registry,
            inherited: None,
            line,
        }
    }

    /// The same, for `purpose`.
    #[must_use]
    pub fn of(self, purpose: Purpose) -> Self {
        Self { purpose: Some(purpose), ..self }
    }
}

impl Version {
    /// `text`, when there is any.
    #[must_use]
    pub fn read(text: Option<&str>) -> Self {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map_or(Self::Unsaid, |text| Self::Is(text.to_owned()))
    }
}

impl Manifest {
    /// One that says nothing but its `name`, by which code calls it too.
    #[must_use]
    pub fn new(name: Option<String>) -> Self {
        Self {
            called: name.clone(),
            name,
            parent: Parent::None,
            workspace: None,
            roots: Vec::new(),
            programs: Vec::new(),
            entries: Vec::new(),
            dependencies: Vec::new(),
            reach: Reach::Needed,
            version: Version::Unsaid,
            instead: Vec::new(),
        }
    }
}

impl Manifest {
    /// The same, which takes `instead`: for all of its workspace, when it is the root of one.
    #[must_use]
    pub fn replacing(mut self, instead: impl IntoIterator<Item = Replacement>) -> Self {
        let own = self.workspace.as_mut().map_or(&mut self.instead, |all| &mut all.instead);
        own.extend(instead);
        self
    }
}

impl Workspace {
    /// Its own package and those at `packages`, taken wherever one fits.
    #[must_use]
    pub fn new(packages: impl IntoIterator<Item = String>) -> Self {
        Self {
            packages: std::iter::once(".".to_owned()).chain(packages).collect(),
            links: Some(true),
            offers: Vec::new(),
            whole: true,
            instead: Vec::new(),
            joint: false,
        }
    }
}

impl From<Dependency> for Replacement {
    /// Whatever version is asked for.
    fn from(by: Dependency) -> Self {
        Self { of: Version::Unsaid, fitting: false, by }
    }
}
