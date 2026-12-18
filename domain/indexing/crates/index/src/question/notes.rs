use std::collections::BTreeMap;

use anyhow::Result;
use store::{Declaration, Directory};

use crate::{Index, answer::Note};

/// All that was noted of what is in `within`, and whether what each is of is there still.
pub(crate) fn answer(index: &Index, within: &str) -> Result<Vec<Note>> {
    let store = &index.store;
    let mut declared: BTreeMap<String, Vec<Declaration>> = BTreeMap::new();
    let mut all = Vec::new();
    for note in store.notes().find_under(&Directory::from(index.folder.path(within)?))? {
        if !declared.contains_key(&note.path) {
            declared.insert(note.path.clone(), store.declarations().find_in_file(&note.path)?);
        }
        let there = &declared[&note.path];
        all.push(Note::new(note, there));
    }
    Ok(all)
}
