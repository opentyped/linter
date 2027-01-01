//! Rooted source reads and the exact lines presented for review.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use error::{Error, Kind};
use position::Lines;
use source::{Excerpt, Root};

#[test]
fn displayed_range() {
    let lines = Lines { first: 2.into(), last: 20.into() };
    let excerpt = Excerpt::of("header\r\nβ\r\n\r\nlast\r\n", lines);
    assert_eq!(excerpt.to_string(), "2\tβ\n3\t\n4\tlast");
    assert_eq!(excerpt.range(), Some(Lines { first: 2.into(), last: 4.into() }));
    assert_eq!(Excerpt::of("only\n", lines).range(), None);
    let leading = Lines { first: 0.into(), last: 1.into() };
    assert_eq!(Excerpt::of("only", leading).range(), Some(Lines::one(1.into())));
}

#[test]
fn raw_source_errors() -> Result<()> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("raw-source");
    fs::create_dir_all(&directory)?;
    let root = Root { here: directory.clone(), directory };
    fs::write(root.directory.join("raw"), b"a\xffb")?;
    assert_eq!(root.read("raw")?, b"a\xffb");
    assert_eq!(root.lines("raw", Lines::one(1.into()))?.text(), "a�b");
    assert_eq!(Error::from(root.text("raw").unwrap_err()).kind, Kind::InvalidArgument);
    let missing = root.read("missing").err().context("expected a missing file")?;
    assert!(missing.is::<std::io::Error>());
    assert_eq!(Error::from(missing).kind, Kind::NotFound);
    Ok(())
}

#[cfg(unix)]
#[test]
fn links_stay_unparsed() -> Result<()> {
    use download::Cache;
    use source::{Builtins, Entry};
    use std::os::unix::fs::symlink;

    let directory =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("links-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let root = Root { here: directory.clone(), directory };
    let path = |name: &str| root.directory.join(name);
    fs::create_dir(path("original"))?;
    fs::write(path("original/ok.py"), "def valid(): pass\n")?;
    fs::write(path("original/other.py"), "def private(): pass\n")?;
    fs::hard_link(path("original/other.py"), path("hard.py"))?;
    symlink("original", path("alias"))?;
    symlink("original/ok.py", path("link.py"))?;
    let names = ["alias/ok.py", "hard.py", "link.py", "original/ok.py"];
    let entries = names.map(|name| Entry::File(name.into()));
    let code = Builtins::default().read(&entries, &root, &Cache::locate()?)?;
    assert_eq!(code.files.len(), names.len());
    for file in &code.files[..3] {
        assert!(file.parsed.is_none());
        assert!(file.unit.declarations.is_empty());
        assert_eq!(file.unit.error, Some(0.into()));
        let error = root.lines(&file.path, Lines::one(1.into())).unwrap_err();
        assert_eq!(Error::from(error).kind, Kind::FailedPrecondition);
    }
    assert!(code.files[3].unit.declarations.iter().any(|d| d.name == "valid"));
    fs::remove_dir_all(&root.directory)?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn linked_manifest() -> Result<()> {
    use download::Cache;
    use source::{Builtins, Entry};
    use std::os::unix::fs::symlink;

    let directory =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("manifest-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let root = Root { here: directory.clone(), directory };
    fs::write(root.directory.join("cost.go"), "package cost\n")?;
    let manifest = root.directory.join("go.mod");
    symlink("private-target", &manifest)?;
    let entries = [Entry::File("cost.go".into()), Entry::File("go.mod".into())];
    let cache = Cache::locate()?;
    let mut builtins = Builtins::default();
    let error = builtins.read(&entries, &root, &cache).err().context("expected refusal")?;
    let failure = Error::from(error);
    assert_eq!(failure.kind, Kind::FailedPrecondition);
    assert!(failure.message.contains("go.mod"));
    assert!(!failure.message.contains("private-target"));
    fs::remove_file(&manifest)?;
    fs::write(&manifest, "module example.org/cost\n")?;
    assert_eq!(builtins.read(&entries, &root, &cache)?.files.len(), 2);
    fs::remove_dir_all(&root.directory)?;
    Ok(())
}

#[test]
fn member_callback_and_call() -> Result<()> {
    use lang::unit::reference::Role::{Member, Value};

    let unit = source::Languages::offline()("calls.ts", "api.run(this.run, this.run())")?
        .context("missing TypeScript")?;
    assert_eq!(unit.error, None);
    let sites = unit.links.references.iter().map(|r| (r.location.span, r.role, r.called));
    assert_eq!(
        sites.collect::<Vec<_>>(),
        [
            ((0..7).into(), Value, true),
            ((13..16).into(), Member, false),
            ((23..26).into(), Member, true)
        ]
    );
    Ok(())
}

#[test]
fn adjacent_macro_clauses() -> Result<()> {
    let text = r#"defmodule Tools do
  @doc "first"
  defmacro f(x) when is_atom(x), do: x
  @deprecated "second"
  defmacro f(y), do: y
  defmacro f(x, y), do: {x, y}
  defmacro f(z), do: z
end"#;
    let unit = source::Languages::offline()("tools.ex", text)?.context("missing Elixir")?;
    assert_eq!(unit.error, None);
    let macros = &unit.declarations[2..];
    let arities = macros.iter().map(|item| item.signature.params.len());
    assert_eq!(arities.collect::<Vec<_>>(), [1, 2, 1]);
    let first = &macros[0];
    assert_eq!(first.kind, lang::unit::declaration::Kind::Macro);
    assert_eq!(first.name, "f");
    assert_eq!(first.signature.params[0].name, "x");
    assert_eq!(first.attributes, ["@doc \"first\"", "@deprecated \"second\""]);
    assert_eq!(first.lines, Lines { first: 3.into(), last: 5.into() });
    assert_eq!(first.source.span.end, text.find("\n  defmacro f(x, y)").context("next macro")?);
    Ok(())
}
