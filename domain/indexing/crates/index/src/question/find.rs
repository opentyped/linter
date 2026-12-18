use anyhow::{Result, ensure};

use crate::{
    Index,
    answer::{Declaration, Declarations},
    subject::Subject,
};

/// The first `max` things called `name`, or a part of it, and whether there are more; where none is and `name`
/// says what it is in, the one it names.
pub(crate) fn answer(index: &Index, name: &str, max: u32) -> Result<Declarations> {
    // One more than is asked for says so.
    let found = index.store.declarations().find_called(name, max.saturating_add(1))?;
    if found.is_empty() && name.contains(['.', ':']) {
        return Ok(Declarations::from(Declaration::from(
            Subject::named(index, name)?.declaration(),
        )));
    }
    ensure!(!found.is_empty(), "nothing is called `{name}`: `*` is any text");
    Ok(Declarations::first(&found, max as usize))
}
