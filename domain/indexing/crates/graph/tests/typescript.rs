//! File resolution and re-exports in the two languages that share these modules.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Target};
use source::{Code, Languages, Root, Selection};
use wasm::runtime;

fn repository(name: &str) -> Result<PathBuf> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory)?;
    }
    git2::Repository::init(&directory)?;
    Ok(directory)
}

fn read(directory: PathBuf) -> Result<Graph> {
    let files = source::Repository::open(&directory)?.entries(&directory)?.all;
    let root = Root { here: directory.clone(), directory };
    let runtime = runtime::start()?;
    let languages = Languages::builtin(&files, &root, &Cache::locate()?, &runtime)?;
    let selection = Selection::written(&files, &root, &languages);
    Ok(Code::read(&root, &languages, selection, &|_| false, &runtime)?.into())
}

fn imported<'a>(graph: &'a Graph, path: &str) -> Result<&'a Target> {
    let file = graph.file(path).with_context(|| format!("missing {path}"))?;
    let import = graph.references_of(file).iter().find(|one| one.imported);
    Ok(&import.with_context(|| format!("missing import in {path}"))?.target)
}

fn points_to(graph: &Graph, client: &str, expected: &str) -> Result<()> {
    let target = imported(graph, client)?;
    let file = target.file().with_context(|| format!("unresolved import in {client}"))?;
    assert_eq!(graph.files[file.index()].path, expected, "{client}");
    Ok(())
}

#[test]
fn imports_distinguish_output_formats_and_explicit_indexes() -> Result<()> {
    let directory = repository("typescript-paths")?;
    for path in [
        "plain.ts",
        "mixed.ts",
        "mixed.mts",
        "mixed.cts",
        "view.ts",
        "view/index.ts",
        "only/index.ts",
        "types.d.mts",
    ] {
        let file = directory.join(path);
        fs::create_dir_all(file.parent().context("missing directory")?)?;
        let code = if path.ends_with(".d.mts") {
            "export declare const badge: number;"
        } else {
            "export const badge = 1;"
        };
        fs::write(file, code)?;
    }
    let cases = [
        ("plain.mjs", None),
        ("plain.cjs", None),
        ("plain.js", Some("plain.ts")),
        ("mixed.mjs", Some("mixed.mts")),
        ("mixed.cjs", Some("mixed.cts")),
        ("mixed.js", Some("mixed.ts")),
        ("types.mjs", Some("types.d.mts")),
        ("plain/index", None),
        ("plain/index.js", None),
        ("view", Some("view.ts")),
        ("view/index", Some("view/index.ts")),
        ("view/index.js", Some("view/index.ts")),
        ("only", Some("only/index.ts")),
        ("only/index", Some("only/index.ts")),
    ];
    for (i, (path, _)) in cases.iter().enumerate() {
        let code = format!("import {{ badge }} from './{path}';\nexport const price = badge;\n");
        fs::write(directory.join(format!("client{i}.ts")), code)?;
    }
    let graph = read(directory)?;
    for (i, (path, expected)) in cases.iter().enumerate() {
        let client = format!("client{i}.ts");
        if let Some(expected) = expected {
            points_to(&graph, &client, expected)?;
        } else {
            assert_eq!(imported(&graph, &client)?, &Target::Unknown, "{path}");
        }
    }
    Ok(())
}

#[test]
fn alias_endings() -> Result<()> {
    let directory = repository("alias-endings")?;
    fs::write(
        directory.join("tsconfig.json"),
        r#"{"compilerOptions":{"paths":{"@/*":["./lib/*"],"fixed/*":["./lib/db.js"]}}}"#,
    )?;
    fs::create_dir(directory.join("lib"))?;
    for path in ["lib/db.ts", "lib/db.js"] {
        fs::write(directory.join(path), "export function save() {}")?;
    }
    let cases = [
        ("client.ts", "@/db.js", "lib/db.ts"),
        ("fixed.ts", "fixed/db.js", "lib/db.js"),
        ("client.js", "@/db.js", "lib/db.js"),
    ];
    for (client, name, _) in cases {
        let code = format!("import {{ save }} from '{name}';\nexport function run() {{ save(); }}");
        fs::write(directory.join(client), code)?;
    }
    let graph = read(directory)?;
    for (client, _, expected) in cases {
        points_to(&graph, client, expected)?;
        let file = graph.file(client).context("missing client")?;
        let call = graph.references_of(file).iter().find(|reference| reference.called);
        let target = &call.context("missing call")?.target;
        assert_eq!(target, imported(&graph, client)?, "{client}");
    }
    Ok(())
}

#[test]
fn require_does_not_infer_module_format_endings() -> Result<()> {
    let directory = repository("require-endings")?;
    for folder in ["esm", "cjs", "both", "plain"] {
        let root = directory.join(folder);
        fs::create_dir(&root)?;
        fs::write(root.join("client.cjs"), r#"module.exports = require("./x");"#)?;
    }
    for path in ["esm/x.mjs", "cjs/x.cjs", "both/x.mjs", "both/x.cjs", "plain/x.js"] {
        let code = if Path::new(path).extension().is_some_and(|ext| ext == "mjs") {
            "export default 1;"
        } else {
            "module.exports = 1;"
        };
        fs::write(directory.join(path), code)?;
    }
    for ending in ["mjs", "cjs"] {
        let code = format!("module.exports = require('./x.{ending}');");
        fs::write(directory.join(format!("both/{ending}.cjs")), code)?;
    }
    let graph = read(directory)?;
    for folder in ["esm", "cjs", "both"] {
        let client = format!("{folder}/client.cjs");
        assert_eq!(imported(&graph, &client)?, &Target::Unknown, "{client}");
    }
    points_to(&graph, "plain/client.cjs", "plain/x.js")?;
    points_to(&graph, "both/mjs.cjs", "both/x.mjs")?;
    points_to(&graph, "both/cjs.cjs", "both/x.cjs")
}

#[test]
fn default_can_be_on_either_side_of_a_reexport() -> Result<()> {
    let directory = repository("default-reexports")?;
    for ext in ["js", "ts"] {
        let root = directory.join(ext);
        fs::create_dir(&root)?;
        fs::write(root.join(format!("view.{ext}")), "export class View {}\nexport default View;")?;
        for (name, specifier) in
            [("named", "default as Screen"), ("alias", "View as default"), ("plain", "default")]
        {
            let code = format!("export {{ {specifier} }} from './view.js';");
            fs::write(root.join(format!("{name}.{ext}")), code)?;
        }
        fs::write(
            root.join(format!("client.{ext}")),
            "import { Screen } from './named.js';\nexport function render() { return new Screen(); }",
        )?;
        fs::write(
            root.join(format!("missing.{ext}")),
            "export {default as Screen} from './absent.js';",
        )?;
    }
    let graph = read(directory)?;
    for ext in ["js", "ts"] {
        for name in ["named", "alias", "plain"] {
            points_to(&graph, &format!("{ext}/{name}.{ext}"), &format!("{ext}/view.{ext}"))?;
        }
        let client = graph.file(&format!("{ext}/client.{ext}")).context("missing client")?;
        let calls_view = graph
            .references_of(client)
            .iter()
            .filter(|one| !one.imported)
            .filter_map(|one| one.target.declaration())
            .any(|id| graph.declarations[id.index()].syntax.name == "View");
        assert!(calls_view, "{ext}: Screen should resolve to View");
        assert_eq!(imported(&graph, &format!("{ext}/missing.{ext}"))?, &Target::Unknown);
    }
    Ok(())
}
