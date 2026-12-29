//! Open evidence is visible until the stage closes. The original submissions stay on the run.
use crate::{Item, Run, design::CONSOLIDATE, stage};
use std::fmt::{self, Display, Formatter};

pub(super) struct Document<'a>(pub(super) &'a Run);

impl Display for Document<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let run = self.0;
        writeln!(f, "# {} · Run {}\n\n{}", run.name, run.id, run.request)?;
        if let Some(next) = run.links.superseded_by {
            writeln!(f, "\nReplaced by run #{next}.")?;
        }
        let sealed = stage::sealed(&run.items);
        for items in run.items.split_inclusive(|item| item.task.id == CONSOLIDATE) {
            if items.iter().all(|item| item.status == "pending") {
                break;
            }
            writeln!(f, "\n## {}\n", items[0].stage)?;
            write_stage(f, items, sealed)?;
        }
        Ok(())
    }
}

fn write_stage(out: &mut Formatter<'_>, items: &[Item], sealed: bool) -> fmt::Result {
    if let Some(item) = items.last()
        && item.task.id == CONSOLIDATE
        && item.status == "done"
    {
        return item.note.lines().try_for_each(|line| writeln!(out, "- {line}"));
    }
    for item in items.iter().filter(|item| item.status != "pending") {
        writeln!(out, "### {}. {} · {}\n", item.position, item.task.id, item.status)?;
        writeln!(out, "{}\n", item.visible_note(sealed))?;
    }
    Ok(())
}
