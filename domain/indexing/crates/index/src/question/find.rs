use std::slice;

use anyhow::{Result, ensure};
use error::Kind;

use super::Subject;
use crate::{Index, answer::Declarations};

/// The first `max` things called `name`, or a part of it, and whether there are more; where none is and `name`
/// says what it is in, the one it names.
pub(crate) fn answer(index: &Index, name: &str, max: u32) -> Result<Declarations> {
    // One more than is asked for says so.
    let found = index.store.declarations().find_by_name(name, max.saturating_add(1))?;
    if found.is_empty() && name.contains(['.', ':']) {
        return Ok(Declarations::from(slice::from_ref(Subject::named(index, name)?.declaration())));
    }
    ensure!(
        !found.is_empty(),
        Kind::NotFound.message(format!("nothing is called `{name}`: `*` is any text"))
    );
    Ok(Declarations::first(&found, max as usize))
}
