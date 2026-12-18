//! Where a file is among the layers of a spec.

use anyhow::Result;
use spec::{File, Path, Spec};

const LAYERS: &str = r#"
layer "apps" "apps/*" {
    layer "api" "src/api"
    layer "main" "src/*.rs"
}
layer "packages" "packages/**"
"#;

#[test]
fn places_nest() -> Result<()> {
    let spec: Spec = LAYERS.parse()?;
    let places = |path: &str| -> Vec<(String, String)> {
        let path = Path::from(path);
        let file =
            if path.as_str().contains("/src/") { File::Stem(path) } else { File::Plain(path) };
        let places = spec.layers().place(&file);
        places
            .into_iter()
            .map(|place| (place.layer.to_string(), place.instance.to_string()))
            .collect()
    };
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let server = pair("apps", "apps/server");
    assert_eq!(places("apps/server/Cargo.toml"), std::slice::from_ref(&server));
    let api = [server.clone(), pair("api", "apps/server/src/api")];
    assert_eq!(places("apps/server/src/api.rs"), api);
    assert_eq!(places("apps/server/src/api/routes/users.rs"), api);
    assert_eq!(places("apps/server/src/main.rs"), [server, pair("main", "apps/server/src/main")]);
    assert_eq!(places("README.md"), []);
    assert_eq!(places(""), []);
    Ok(())
}
