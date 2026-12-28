//! A concepts table defines local code entities before the entities they compose.
use anyhow::{Result, ensure};
use error::Error;
use std::collections::BTreeSet;

pub(super) const RULES: &[&str] = &[
    "Give each core entity or collection one row. Use its exact code name in backticks. Qualify ambiguous names.",
    "Define what it represents in one sentence. Distinguish an item from the collection that contains it.",
    "List each direct part once, in backticks, separated by commas. Define each part first. Use — when no other listed entity is a part.",
    "Verify names and containment against the source. A call or a lookup alone does not establish containment.",
    "Keep procedures, design decisions and field inventories out of the table.",
];

pub(super) const STARTER: &str = "\
# Package name

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `` |  | — |
";

pub(super) const EXAMPLE: &str = "\
# Source files

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `File` | One source file identified by its project path. | — |
| `Files` | The project's source files indexed by path. | `File` |
";

type Lines<'a> = std::iter::Enumerate<std::str::Lines<'a>>;

pub(super) fn validate(body: &str) -> Result<()> {
    let mut lines = body.trim_end().lines().enumerate();
    header(&mut lines)?;
    let mut earlier = BTreeSet::new();
    for (number, line) in lines {
        row(line, &mut earlier).map_err(|why| invalid(&format!("Line {} · {why}", number + 1)))?;
    }
    ensure!(!earlier.is_empty(), invalid("Add at least one entity row."));
    Ok(())
}

fn invalid(message: &str) -> Error {
    Error::invalid_argument(message).at("body")
}

fn header(lines: &mut Lines<'_>) -> Result<()> {
    headings(lines)?;
    let columns = cells(next_text(lines));
    ensure!(
        columns == Some(["Entity", "Definition", "Parts"]),
        invalid("Start the table with | Entity | Definition | Parts |.")
    );
    let divider = lines.next().and_then(|(_, line)| cells(line));
    ensure!(
        divider == Some(["---"; 3]),
        invalid("Put | --- | --- | --- | directly below the table header.")
    );
    Ok(())
}

fn headings(lines: &mut Lines<'_>) -> Result<()> {
    let title = next_text(lines);
    ensure!(
        title.strip_prefix('#').is_some_and(|text| text.starts_with([' ', '\t'])
            && text.contains(|c: char| !c.is_whitespace() && c != '#')),
        invalid("Start with # followed by a meaningful title.")
    );
    ensure!(
        next_text(lines) == "## Entities",
        invalid("Put ## Entities directly after the title.")
    );
    Ok(())
}

fn next_text<'a>(lines: &mut Lines<'a>) -> &'a str {
    lines
        .find(|(_, line)| !line.trim().is_empty())
        .and_then(|(_, line)| unindent(line))
        .unwrap_or_default()
}

fn unindent(line: &str) -> Option<&str> {
    let text = line.trim_start_matches(' ');
    (line.len() - text.len() <= 3).then(|| text.trim_end_matches([' ', '\t']))
}

fn cells(line: &str) -> Option<[&str; 3]> {
    if line.contains("\\|") {
        return None;
    }
    let text = unindent(line)?.strip_prefix('|')?.strip_suffix('|')?;
    let mut cols = text.split('|').map(str::trim);
    let fields = [cols.next()?, cols.next()?, cols.next()?];
    cols.next().is_none().then_some(fields)
}

fn is_name(value: &str) -> bool {
    let Some(name) = value.strip_prefix('`').and_then(|s| s.strip_suffix('`')) else {
        return false;
    };
    name.contains(|c: char| c.is_alphanumeric() || matches!(c, '_' | '$'))
        && !name.contains(['`', ',', '|', '\\'])
        && !name.contains(char::is_whitespace)
}

fn row<'a>(line: &'a str, earlier: &mut BTreeSet<&'a str>) -> Result<()> {
    let Some([entity, definition, parts]) = cells(line) else {
        anyhow::bail!("Use only table rows with three cells between outer pipes.");
    };
    ensure!(is_name(entity), "Use a backticked code name without spaces, like `File`.");
    ensure!(!earlier.contains(entity), "Use a unique entity name.");
    ensure!(!definition.is_empty(), "Add a definition for this entity.");
    if parts != "—" {
        check_parts(parts, entity, earlier)?;
    }
    earlier.insert(entity);
    Ok(())
}

fn check_parts(parts: &str, entity: &str, earlier: &BTreeSet<&str>) -> Result<()> {
    let mut seen = BTreeSet::new();
    for part in parts.split(',').map(str::trim) {
        ensure!(is_name(part), "Use — for a leaf or separate backticked parts with commas.");
        ensure!(part != entity, "An entity cannot be its own part.");
        ensure!(earlier.contains(part), "Define each part in an earlier row.");
        ensure!(seen.insert(part), "List each part only once.");
    }
    Ok(())
}
