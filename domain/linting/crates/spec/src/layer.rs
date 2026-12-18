use std::slice::from_ref;

use globset::GlobMatcher;

use config::Level;

use crate::text::Line;

/// A name for a set of paths, and the layers inside it.
pub struct Layer {
    /// What the spec calls it.
    pub name: String,
    /// What it is for, in words.
    pub description: Option<String>,
    /// How general it is, when it says so itself.
    pub level: Option<Level>,
    /// Directories or files, relative to the layer around it.
    pub paths: Vec<GlobMatcher>,
    /// The layers inside it.
    pub layers: Vec<Self>,
    /// Its line in the spec.
    pub line: Line,
}

/// Where a file belongs, at one depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The layer's name.
    pub layer: String,
    /// What the layer's path matched: a directory or a file. One that is one with the directory
    /// of its name is without what it ends in.
    pub instance: String,
    /// How general it is: as it says, or as the layer around it.
    pub level: Option<Level>,
}

/// A file, as layers see it.
#[derive(Clone, Copy, Debug)]
pub struct Located<'a> {
    /// Its path from the root.
    pub path: &'a str,
    /// Whether its language has it be one with the directory of its name: what `api` is, and
    /// what is in `api/`.
    pub joined: bool,
}

/// The layers `file` is in, outermost first.
#[must_use]
pub fn place(layers: &[Layer], file: Located) -> Vec<Place> {
    let mut places = Vec::new();
    let (mut layers, mut base, mut rest) = (layers, String::new(), file);
    let mut level = None;
    while let Some((layer, matched)) =
        layers.iter().find_map(|layer| Some((layer, layer.instance(rest)?)))
    {
        let instance = join(&base, matched);
        level = layer.level.or(level);
        places.push(Place { layer: layer.name.clone(), instance: instance.clone(), level });
        rest = rest.below(matched);
        (layers, base) = (&layer.layers, instance);
    }
    places
}

/// The paths of `layers`, or of those inside them, that none of `files` is at; all of a layer
/// that is nowhere, and nothing of what is inside that.
#[must_use]
pub fn empty<'a>(layers: &'a [Layer], files: &[Located]) -> Vec<(&'a Layer, &'a str)> {
    let of = |layer: &'a Layer| {
        let is = |path: &GlobMatcher, file: &Located| start(from_ref(path), *file).is_some();
        let idle = layer.paths.iter().filter(|path| !files.iter().any(|file| is(path, file)));
        let idle = idle.map(|path| (layer, path.glob().glob())).collect::<Vec<_>>();
        let rest = files.iter().filter_map(|file| Some(file.below(layer.instance(*file)?)));
        let inside: Vec<Located> = rest.collect();
        if inside.is_empty() { idle } else { [idle, empty(&layer.layers, &inside)].concat() }
    };
    layers.iter().flat_map(of).collect()
}

/// Two layers side by side that both have `file`: which of them it is in, the spec does not
/// say.
#[must_use]
pub fn overlap<'a>(layers: &'a [Layer], file: Located) -> Option<(&'a Layer, &'a Layer)> {
    let mut both = layers.iter().filter_map(|layer| Some((layer, layer.instance(file)?)));
    let (first, matched) = both.next()?;
    if let Some((second, _)) = both.next() {
        return Some((first, second));
    }
    overlap(&first.layers, file.below(matched))
}

/// The layers inside the one at `path`, or all of them when it is empty, and those inside each:
/// `runtime`, `runtime/host`.
#[must_use]
pub fn inside(layers: &[Layer], path: &[String]) -> Vec<String> {
    let Some((first, rest)) = path.split_first() else {
        let of = |layer: &Layer| {
            let inner = inside(&layer.layers, &[]).into_iter();
            let inner = inner.map(|inner| format!("{}/{inner}", layer.name));
            std::iter::once(layer.name.clone()).chain(inner).collect::<Vec<_>>()
        };
        return layers.iter().flat_map(of).collect();
    };
    let layer = layers.iter().find(|layer| layer.name == *first);
    layer.map_or_else(Vec::new, |layer| inside(&layer.layers, rest))
}

impl Located<'_> {
    /// The same from `start`, a directory it is in; of no path when that is all of it.
    fn below(self, start: &str) -> Self {
        Self { path: self.path[start.len()..].strip_prefix('/').unwrap_or_default(), ..self }
    }
}

impl Layer {
    /// The shortest start of the path of `file` this layer matches.
    fn instance<'a>(&self, file: Located<'a>) -> Option<&'a str> {
        start(&self.paths, file)
    }
}

/// The shortest start of the path of `file` that one of `globs` matches.
fn start<'a>(globs: &[GlobMatcher], file: Located<'a>) -> Option<&'a str> {
    let path = file.path;
    if path.is_empty() {
        return None;
    }
    let hit = |text: &str| globs.iter().any(|glob| glob.is_match(text));
    let parents = path.match_indices('/').map(|(at, _)| &path[..at]);
    let name = path.rfind('/').map_or(0, |at| at + 1);
    let stem = path[name..].rfind('.').filter(|at| *at > 0).map_or(path, |at| &path[..name + at]);
    let own = if file.joined { stem } else { path };
    parents.chain([own]).find(|part| hit(part)).or_else(|| hit(path).then_some(own))
}

fn join(base: &str, rest: &str) -> String {
    if base.is_empty() { rest.to_owned() } else { format!("{base}/{rest}") }
}

#[cfg(test)]
mod tests {
    use crate::{Located, Spec};

    #[test]
    fn places_nest() -> anyhow::Result<()> {
        let spec = Spec::parse(
            r#"
            layer "apps" "apps/*" {
                layer "api" "src/api"
                layer "main" "src/*.rs"
            }
            layer "packages" "packages/**"
            "#,
        )?;
        let places = |path: &str| -> Vec<(String, String)> {
            let joined = path.contains("/src/");
            let places = super::place(&spec.layers, Located { path, joined });
            places.into_iter().map(|place| (place.layer, place.instance)).collect()
        };
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        let server = pair("apps", "apps/server");
        assert_eq!(places("apps/server/Cargo.toml"), std::slice::from_ref(&server));
        let api = [server.clone(), pair("api", "apps/server/src/api")];
        assert_eq!(places("apps/server/src/api.rs"), api);
        assert_eq!(places("apps/server/src/api/routes/users.rs"), api);
        assert_eq!(
            places("apps/server/src/main.rs"),
            [server, pair("main", "apps/server/src/main")]
        );
        assert_eq!(places("README.md"), []);
        Ok(())
    }
}
