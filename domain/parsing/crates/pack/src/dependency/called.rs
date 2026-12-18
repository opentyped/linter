/// The name code calls a dependency by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Called {
    /// Its package's own name, as code writes it: the package found there may say another.
    Package(String),
    /// A name the manifest gives it, whatever the package's is.
    Renamed(String),
    /// None: code names what is in packages, as namespaces, and not packages.
    Unnamed,
}
