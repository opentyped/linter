//! Installed code stops a check before it starts, until Git or the spec leaves it out.

use std::{fs, path::Path};

use anyhow::Result;
use arch::{Arch, Linter};
use download::Cache;
use git2::Repository;
use host::Trust;
use spec::DigestMap;

#[test]
fn installed_code_is_refused() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("installed");
    let cache = Cache::locate()?;
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    fs::create_dir_all(place.join("node_modules/left/node_modules/pad"))?;
    Repository::init(&place)?;
    fs::write(place.join("main.js"), "export const one = 1;\n")?;
    fs::write(place.join("node_modules/left/index.js"), "var x\n")?;
    fs::write(place.join("node_modules/left/node_modules/pad/index.js"), "var x\n")?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize()?;
    let spec =
        format!("language \"{}/domain/parsing/languages/javascript.toml\"\n", root.display());
    let check = |spec: &str| -> Result<()> {
        fs::create_dir_all(place.join(".stopslop"))?;
        fs::write(place.join(".stopslop/stopslop.spec"), spec)?;
        let arch = Arch::open(&place, &cache)?;
        arch.save(&arch.pin(&DigestMap::default())?)?;
        Linter::locked(&arch)?.lint(Trust::Programs).map(drop)
    };

    let refused = check(&spec).err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(refused.contains("node_modules: 2 files"), "{refused}");

    check(&format!("{spec}ignore \"node_modules/**\" reason=\"committed on purpose\"\n"))?;
    fs::write(place.join(".gitignore"), "node_modules\n*.cfg\n")?;
    check(&spec)?;

    // What marks it may be ignored, when it is not.
    fs::create_dir(place.join("env"))?;
    fs::write(place.join("env/pyvenv.cfg"), "")?;
    fs::write(place.join("env/site.js"), "var x\n")?;
    let python =
        format!("{spec}language \"{}/domain/parsing/languages/python.toml\"\n", root.display());
    assert!(check(&python).is_err_and(|error| format!("{error:#}").contains("  env: 1 file\n")));
    fs::remove_dir_all(place.join("env"))?;

    // A repository inside is listed by Git as one thing: nothing in it would be seen.
    Repository::init(place.join("inner"))?;
    fs::write(place.join("inner/a.js"), "var x\n")?;
    let refused = check(&spec).err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(refused.contains("inner/ is a Git repository"), "{refused}");
    Ok(())
}
