use crate::{Layer, Path, contract::Request};

/// The part of the spec where a line is, and the files there.
#[derive(Clone, Debug, Default)]
pub struct Place {
    /// The layer it is in: none at the top of the spec.
    pub layer: Layer,
    /// The layers beside it, itself among them, each followed by those inside it, in the order the spec writes
    /// them: `runtime`, `runtime/host`.
    pub beside: Vec<Layer>,
    /// The layers inside it in the same way, or all of them at the top.
    pub within: Vec<Layer>,
    /// Each directory or file that is an instance of the layer: the root at the top.
    pub instances: Vec<Path>,
    /// Every file in them, Git ignoring none.
    pub files: Vec<Path>,
    /// Those of them in a language the linter reads, tests aside.
    pub sources: Vec<Path>,
    /// Those of them Git does not track yet.
    pub untracked: Vec<Path>,
}

impl From<Request> for Place {
    fn from(request: Request) -> Self {
        let Request { layers: names, beside, within, instances, files, sources, untracked, .. } =
            request;
        let paths = |texts: Vec<String>| texts.into_iter().map(Path::from).collect();
        let layers =
            |texts: Vec<String>| texts.iter().map(|text| Layer::from(text.as_str())).collect();
        Self {
            layer: names.into_iter().collect(),
            beside: layers(beside),
            within: layers(within),
            instances: paths(instances),
            files: paths(files),
            sources: paths(sources),
            untracked: paths(untracked),
        }
    }
}
