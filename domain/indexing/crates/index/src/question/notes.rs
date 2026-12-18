use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use store::Directory;

use crate::{Index, answer::Note};

/// All that was noted of what is in `within`, and whether what each is of is there still.
pub(crate) fn answer(index: &Index, within: &str) -> Result<Vec<Note>> {
    let store = &index.store;
    let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut all = Vec::new();
    for note in store.notes().find_under(&Directory::from(index.folder.path(within)?))? {
        if !names.contains_key(&note.path) {
            let there = store.declarations().find_in_file(&note.path)?;
            names.insert(note.path.clone(), there.into_iter().map(|one| one.qualified).collect());
        }
        let gone = !names[&note.path].contains(&note.qualified);
        all.push(Note { of: note.anchor(), author: note.author, text: note.text, gone });
    }
    Ok(all)
}
