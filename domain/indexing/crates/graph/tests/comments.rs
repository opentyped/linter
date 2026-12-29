//! The range a rule can exempt for each comment, including the comment's own line.

use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::Graph;
use lang::Parser;
use source::{Builtins, Entry, Languages, Root};
use wasm::runtime;

fn ranges(path: &str, code: &str) -> Result<Vec<(u32, u32)>> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("comments");
    fs::create_dir_all(&directory)?;
    fs::write(directory.join(path), code)?;
    let root = Root { here: directory.clone(), directory };
    let files = [Entry::File(path.to_owned())];
    let graph = Graph::from(Builtins::default().read(&files, &root, &Cache::locate()?)?);
    let file = graph.file(path).context("missing fixture")?;
    assert_eq!(file.broken, None, "{path}");
    let range = |comment: &graph::Comment| {
        assert_eq!(comment.line, comment.about.first);
        (comment.line.into(), comment.about.last.into())
    };
    Ok(file.comments.iter().map(range).collect())
}

#[test]
fn repeated_comments() -> Result<()> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mentions");
    fs::create_dir_all(&directory)?;
    let code = r#"function show() {
  return "🦊" /* ghost() */ /* ghost() */ + "genuine()";
}
"#;
    let adjacent = "function hit(x: any) { return x.send(); } function miss() { return 1; }";
    fs::write(directory.join("screen.ts"), format!("{code}{adjacent}"))?;
    let actions = "def ghost(): pass\ndef genuine(): pass\ndef send(): pass\r\n\
        def emit(x): return '🦊', send(), x.send()\r\n\
        def take(x): return x.send, send()\r\n\
        def twice(): return send(), send()\r\n";
    fs::write(directory.join("actions.py"), actions)?;
    let root = Root { here: directory.clone(), directory };
    let files = [Entry::File("actions.py".to_owned()), Entry::File("screen.ts".to_owned())];
    let graph = Graph::from(Builtins::default().read(&files, &root, &Cache::locate()?)?);
    let file = graph.file("screen.ts").context("missing caller")?;
    let comments = file.pieces.iter().filter(|piece| piece.shape == graph::Shape::Comment);
    let positions: Vec<_> = comments
        .map(|piece| {
            let bytes = piece.span.start..piece.span.end;
            let character = code[..bytes.start].chars().count();
            (u32::from(piece.lines.first), bytes, character)
        })
        .collect();
    assert_eq!(positions, [(2, 34..47, 31), (2, 48..61, 45)]);

    let mentions = graph::Mention::all(&graph, &root.directory)?;
    let mut found: Vec<_> = mentions
        .iter()
        .map(|one| {
            let caller = &graph.declarations[one.from.index()].syntax.name;
            (caller.as_str(), one.name.as_str(), u32::from(one.line), one.called)
        })
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("emit", "send", 4, true),
            ("hit", "send", 4, true),
            ("show", "genuine", 2, true),
            ("take", "send", 5, false),
        ]
    );
    Ok(())
}

fn project(name: &str, sources: &[(&str, &str)]) -> Result<(Graph, Root)> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let root = Root { here: directory.clone(), directory };
    let mut files = Vec::new();
    for &(path, code) in sources {
        let file = root.directory.join(path);
        fs::create_dir_all(file.parent().context("missing parent")?)?;
        fs::write(file, code)?;
        files.push(Entry::File(path.to_owned()));
    }
    let graph = Graph::from(Builtins::default().read(&files, &root, &Cache::locate()?)?);
    Ok((graph, root))
}

#[test]
fn selected_imports() -> Result<()> {
    let sources = [
        ("api.py", "def save(): pass\ndef load(): pass\n"),
        ("other.py", "def save(): pass\n"),
        ("client.py", "from api import (save as emit,\n    load)\n"),
        ("api.ts", "export function save() {} export function load() {}\n"),
        ("client.ts", "import {save as emit,\n load} from './api';\n"),
        ("more.js", "export function save() {}\n"),
        ("client.js", "import {save} from './more';\n"),
        ("Cargo.toml", "[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n"),
        (
            "src/lib.rs",
            "mod a; mod b;\nuse crate::{a::/*,🦊}*/save as one,\n    b::{/*note*/save as two}};\n",
        ),
        ("src/a.rs", "pub fn save() {}\n"),
        ("src/b.rs", "pub fn save() {}\n"),
    ];
    let (graph, root) = project("selections", &sources)?;
    let mentions = graph::Mention::all(&graph, &root.directory)?;
    assert!(mentions.is_empty(), "{mentions:?}");
    // Selections with the same path keep query order even when the alias is written first.
    let mut imports = Vec::new();
    for link in graph.references.iter().filter(|link| link.imported) {
        let id = link.target.declaration().context("missing import target")?;
        let target = &graph.declarations[id.index()];
        let path = graph.files[target.file.index()].path.as_str();
        let name = target.syntax.name.as_str();
        let span = link.span.context("missing import token")?;
        imports.push((path, name, u32::from(link.line), span.start..span.end));
    }
    assert_eq!(
        imports,
        [
            ("more.js", "save", 1, 8..12),
            ("api.py", "load", 2, 35..39),
            ("api.py", "save", 1, 17..21),
            ("api.ts", "load", 2, 23..27),
            ("api.ts", "save", 1, 8..12),
            ("src/a.rs", "save", 2, 39..43),
            ("src/b.rs", "save", 3, 68..72),
        ]
    );
    Ok(())
}

#[test]
fn qualified_calls() -> Result<()> {
    let code = "import * as api from './api';\nimport './path//a/*keep*/b';\n\
        export function run() { return api./* save 🦊 */save(); }\n";
    let sources = [("client.ts", code), ("api.ts", "export function save() {}")];
    let (graph, root) = project("qualified-comments", &sources)?;
    let client = graph.file("client.ts").context("missing client")?;
    let links = graph.references_of(client);
    assert!(links.iter().any(|link| link.imported && link.name.text == "./path//a/*keep*/b"));
    let call = links.iter().find(|link| link.called).context("missing call")?;
    let target = call.target.declaration().context("missing call target")?;
    assert_eq!(graph.declarations[target.index()].syntax.name, "save");
    let span = call.span.context("missing call span")?;
    assert_eq!(&code[span.start..span.end], "api./* save 🦊 */save");
    let piece =
        client.pieces.iter().find(|p| p.shape == graph::Shape::Call).context("missing piece")?;
    assert_eq!(piece.text, "api.save");
    assert_eq!(&code[piece.span.start..piece.span.end], "api./* save 🦊 */save()");
    assert!(graph::Mention::all(&graph, &root.directory)?.is_empty());
    Ok(())
}

#[test]
fn python_comments_stop_before_the_next_statement() -> Result<()> {
    let code = "def price(n):
    if n > 0:
        # stopslop:allow nesting -- special rate
        # First tier
        if n == 2:
            return 2
        if n == 3:  # trailing
            return 3
        # Last tier
        if n == 4:
            return 4
        n += 1
    return n
# End
";
    assert_eq!(ranges("rates.py", code)?, [(3, 6), (4, 6), (7, 7), (9, 11), (14, 14)]);
    Ok(())
}

#[test]
fn python_leading_comments_cover_one_method_including_its_body() -> Result<()> {
    let code = "class Bill:
    # First method
    def shared(self):
        # Only this assignment
        total = 1
        return total

    def utils(self):
        return 2

class Rate:
    # Decorated method
    @staticmethod
    def special():
        return 3

    def regular(self):
        return 4
";
    assert_eq!(ranges("bill.py", code)?, [(2, 6), (4, 5), (12, 15)]);
    Ok(())
}

#[test]
fn python_later_decorated_method_keeps_its_comment() -> Result<()> {
    let code = "class Bill:  # trailing
    # Only this method
    def price(self):
        return 1

    # Discount
    # Calculated on demand
    @property
    def discount(self):
        return 2

    def total(self):
        return 3
";
    assert_eq!(ranges("discount.py", code)?, [(1, 1), (2, 4), (6, 10), (7, 10)]);
    Ok(())
}

#[test]
fn python_conditional_with_nested_decorator_is_the_target() -> Result<()> {
    let code = "def price(enabled):
    total = 0
    # stopslop:allow nesting -- local rate
    if enabled:
        @cached
        def rate():
            return 2
        total += rate()
    if total:
        return total
    return 0
";
    assert_eq!(ranges("nested.py", code)?, [(3, 8)]);
    Ok(())
}

#[test]
fn rust_attributes_do_not_end_a_leading_comment() -> Result<()> {
    let code = "// Leading comment
#[inline]
#[must_use]
fn price() -> u32 {
    2
}
fn tax() {}
";
    assert_eq!(ranges("rates.rs", code)?, [(1, 6)]);
    Ok(())
}

fn comment_run(path: &str, header: &str, note: &str, body: &str) -> Result<()> {
    let engine = runtime::start()?;
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).to_owned();
    let root = Root { here: directory.clone(), directory };
    let files = [Entry::File(path.to_owned())];
    let languages = Languages::builtin(&files, &root, &Cache::locate()?, &engine)?;
    let language = languages.reading(path).context("missing language")?;
    let mut parser = Parser::new(&engine)?;
    let start = header.lines().count();
    let mut measure = |count| -> Result<Duration> {
        let code = format!("{header}{}{body}", note.repeat(count));
        let now = Instant::now();
        let unit = parser.read(language, path, &code)?;
        let elapsed = now.elapsed();
        assert_eq!(unit.error, None);
        assert_eq!(unit.comments.len(), count + 1);
        assert_eq!(unit.comments[0].about.last.index(), start - 1);
        for (index, comment) in unit.comments[1..].iter().enumerate() {
            assert_eq!(comment.about.first.index(), start + index);
            assert_eq!(comment.about.last.index(), start + count);
        }
        Ok(elapsed)
    };
    // Warm the grammar before comparing runs. Four times as many lines used to take
    // about 60 times as long. Allow for the grammar's own scanning and scheduling noise.
    measure(128)?;
    let small = measure(256)?;
    let large = measure(1024)?;
    let limit = (small * 32).max(Duration::from_millis(250));
    assert!(large <= limit, "{path} took {small:?} for 256 comments and {large:?} for 1024");
    Ok(())
}

#[test]
fn go_consecutive_comments() -> Result<()> {
    comment_run(
        "notes.go",
        "package bill\nfunc price(n int) int { // trailing\n",
        "    // Rate table\n",
        "    n++\n    return n\n}\n",
    )
}

#[test]
fn python_consecutive_comments() -> Result<()> {
    comment_run(
        "notes.py",
        "def price(n):  # trailing\n",
        "    # Rate table\n",
        "    n += 1\n    return n\n",
    )
}

#[test]
fn separated_comments_do_not_share_a_statement() -> Result<()> {
    let code = "def price(n):
    # First rate
    # Rounded
    n += 1
    # Second rate
    # Rounded
    n += 2
    # No following statement
    # Still no statement
";
    assert_eq!(ranges("separate.py", code)?, [(2, 4), (3, 4), (5, 7), (6, 7), (8, 8), (9, 9)]);
    Ok(())
}

#[test]
fn go_comments_stop_before_the_next_statement() -> Result<()> {
    let code = "package bill

func price(n int) int {
    // Only this assignment
    n += 1
    if n > 0 {
        // stopslop:allow nesting -- special rate
        // First tier
        if n == 2 {
            return 2
        }
        if n == 3 { // trailing
            return 3
        }
        // Last tier
        if n == 4 {
            return 4
        }
        n += 1
    }
    return n
}
// End
";
    assert_eq!(ranges("rates.go", code)?, [(4, 5), (7, 11), (8, 11), (12, 12), (15, 18), (23, 23)]);
    Ok(())
}

#[test]
fn typescript_keeps_method_and_statement_scopes_distinct() -> Result<()> {
    let code = "class Bill {
    // First method
    shared(n: number) {
        // First branch
        if (n > 0) {
            return n;
        }
        return 0; // trailing
    }
    utils() { return 2; }
}
";
    assert_eq!(ranges("bill.ts", code)?, [(2, 9), (4, 7), (8, 8)]);
    Ok(())
}
