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
