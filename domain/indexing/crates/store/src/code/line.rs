use position::Line;
use rusqlite::Row;

/// The line kept at column `at` of `row`, as its number.
pub(crate) fn read(row: &Row, at: usize) -> rusqlite::Result<Line> {
    row.get::<_, u32>(at).map(Line::from)
}
