//! Where a file is among the layers of a spec, and what is wrong of layers against the files there are.

use anyhow::Result;
use position::Line;
use spec::{
    Name, Path, Spec,
    layer::{Chain, File, Files, Places},
};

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
        places.into_iter().map(|place| (place.layer.to_string(), place.path.to_string())).collect()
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

#[test]
fn a_plain_file_is_only_itself() -> Result<()> {
    let spec: Spec = LAYERS.parse()?;
    let places = |path: &str| -> Vec<String> {
        let places = spec.layers().place(&File::Plain(Path::from(path)));
        places.into_iter().map(|place| format!("{} {}", place.layer, place.path)).collect()
    };
    // `src/api` does not claim `src/api.rs`, which `src/*.rs` does.
    assert_eq!(
        places("apps/server/src/api.rs"),
        ["apps apps/server", "main apps/server/src/api.rs"]
    );
    assert_eq!(
        places("apps/server/src/main.rs"),
        ["apps apps/server", "main apps/server/src/main.rs"]
    );
    Ok(())
}

#[test]
fn files_are_found_by_path() -> Result<()> {
    let spec: Spec = LAYERS.parse()?;
    let file = |path| File::Plain(Path::from(path));
    let paths = ["packages/a/b.txt", "README.md", "apps/server/Cargo.toml"];
    let place = |path| (file(path), spec.layers().place(&file(path)));
    let places: Places = paths.into_iter().map(place).collect();
    let instances = |path| -> Option<Vec<&str>> {
        Some(places.get(path)?.iter().map(|instance| instance.path.as_str()).collect())
    };
    assert_eq!(instances("apps/server/Cargo.toml"), Some(vec!["apps/server"]));
    assert_eq!(instances("README.md"), Some(vec![]));
    assert_eq!(instances("apps/server"), None);
    let found = places.file("packages/a/b.txt").map(|file| file.path().as_str());
    assert_eq!(found, Some("packages/a/b.txt"));
    Ok(())
}

/// Layers of which two beside each other claim one file, at the top and inside, and paths no file is in.
const CROWDED: &str = r#"
layer "a" "src" {
    layer "x" "*.rs"
    layer "y" "lib.rs" "mod.rs"
}
layer "b" "src/main.rs"
layer "c" "docs" "none"
layer "d" "empty" { layer "z" "z" }
"#;

fn files() -> Files {
    ["src/lib.rs", "src/main.rs", "docs/readme.md"]
        .map(|path| File::Plain(Path::from(path)))
        .into_iter()
        .collect()
}

fn chain(names: &[&str]) -> Chain {
    names.iter().copied().map(Name::from).collect()
}

#[test]
fn the_first_two_beside_each_other_overlap() -> Result<()> {
    let spec: Spec = CROWDED.parse()?;
    let overlaps = spec.layers().overlaps(&files());
    let told: Vec<String> = overlaps
        .iter()
        .map(|overlap| format!("{} {} {}", overlap.file, overlap.first, overlap.second))
        .collect();
    assert_eq!(told, ["src/lib.rs a/x a/y", "src/main.rs a b"]);
    Ok(())
}

#[test]
fn a_path_no_file_is_in_is_vacant() -> Result<()> {
    let spec: Spec = CROWDED.parse()?;
    let vacancies = spec.layers().vacancies(&files());
    let told: Vec<String> =
        vacancies.iter().map(|vacancy| format!("{} {}", vacancy.layer, vacancy.glob)).collect();
    // What a layer before it holds counts; inside one that claims nothing, nothing is told.
    assert_eq!(told, ["a/y mod.rs", "c none", "d empty"]);
    Ok(())
}

#[test]
fn the_layers_inside_a_chain_are_named_from_there() -> Result<()> {
    let spec: Spec = CROWDED.parse()?;
    let inside = |names: &[&str]| -> Vec<String> {
        spec.layers().inside(&chain(names)).iter().map(ToString::to_string).collect()
    };
    assert_eq!(inside(&[]), ["a", "a/x", "a/y", "b", "c", "d", "d/z"]);
    assert_eq!(inside(&["a"]), ["x", "y"]);
    assert_eq!(inside(&["q"]), Vec::<String>::new());
    let line = spec.layers().get(&chain(&["a", "y"])).map(|layer| layer.line().number());
    assert_eq!(line, Some(Line::from(4)));
    assert!(spec.layers().get(&chain(&["y"])).is_none());
    Ok(())
}
