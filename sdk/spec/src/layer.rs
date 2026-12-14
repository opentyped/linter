use globset::GlobMatcher;

/// A name for a set of paths, and the layers inside it.
pub struct Layer {
    /// What the spec calls it.
    pub name: String,
    /// Directories or files, relative to the layer around it.
    pub paths: Vec<GlobMatcher>,
    /// The layers inside it; the first that matches a file has it.
    pub layers: Vec<Layer>,
}

/// Where a file belongs, at one depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The layer's name.
    pub layer: String,
    /// What the layer's path matched: a directory, or a file without its extension, so
    /// that `api.rs` and `api/` are one.
    pub instance: String,
}

/// The layers `path` is in, outermost first.
#[must_use]
pub fn place(layers: &[Layer], path: &str) -> Vec<Place> {
    let mut places = Vec::new();
    let (mut layers, mut base, mut rest) = (layers, String::new(), path);
    while let Some((layer, matched)) =
        layers.iter().find_map(|layer| Some((layer, layer.instance(rest)?)))
    {
        let instance = join(&base, matched);
        places.push(Place { layer: layer.name.clone(), instance: instance.clone() });
        rest = rest[matched.len()..].strip_prefix('/').unwrap_or_default();
        (layers, base) = (&layer.layers, instance);
    }
    places
}

/// Two layers side by side that both have `path`: which of them it is in, the spec does not
/// say.
#[must_use]
pub fn overlap<'a>(layers: &'a [Layer], path: &str) -> Option<(&'a str, &'a str)> {
    let mut both = layers.iter().filter_map(|layer| Some((layer, layer.instance(path)?)));
    let (first, matched) = both.next()?;
    if let Some((second, _)) = both.next() {
        return Some((&first.name, &second.name));
    }
    let rest = path[matched.len()..].strip_prefix('/').unwrap_or_default();
    overlap(&first.layers, rest)
}

/// The names of the layers beside the one at `path`, its own among them.
#[must_use]
pub fn beside(layers: &[Layer], path: &[String]) -> Vec<String> {
    let outer = path.split_last().map_or(path, |(_, outer)| outer);
    let mut layers = layers;
    for name in outer {
        let layer = layers.iter().find(|layer| layer.name == *name);
        layers = layer.map_or(&[], |layer| &layer.layers);
    }
    layers.iter().map(|layer| layer.name.clone()).collect()
}

impl Layer {
    /// The shortest start of `path` this layer matches.
    fn instance<'a>(&self, path: &'a str) -> Option<&'a str> {
        if path.is_empty() {
            return None;
        }
        let hit = |text: &str| self.paths.iter().any(|glob| glob.is_match(text));
        let parents = path.match_indices('/').map(|(at, _)| &path[..at]);
        let name = path.rfind('/').map_or(0, |at| at + 1);
        let stem =
            path[name..].rfind('.').filter(|at| *at > 0).map_or(path, |at| &path[..name + at]);
        parents.chain([stem]).find(|part| hit(part)).or_else(|| hit(path).then_some(stem))
    }
}

fn join(base: &str, rest: &str) -> String {
    if base.is_empty() { rest.to_owned() } else { format!("{base}/{rest}") }
}

#[cfg(test)]
mod tests {
    use crate::Spec;

    #[test]
    fn places_nest() {
        let spec = Spec::parse(
            r#"
            layer "apps" "apps/*" {
                layer "api" "src/api"
                layer "main" "src/*.rs"
            }
            layer "packages" "packages/**"
            "#,
        )
        .unwrap();
        let places = |path| -> Vec<(String, String)> {
            let places = super::place(&spec.layers, path);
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
    }
}
