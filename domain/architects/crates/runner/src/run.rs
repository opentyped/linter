use std::{
    path::PathBuf,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context as _, Result};
use arch::Arch;
use chat::Endpoint;
use index::Index;
use rayon::ThreadPoolBuilder;
use serde::{Deserialize, Serialize};
use source::Cache;
use store::{job, note};
use team::{Architect, Team};
use tool::Toolbox;

use crate::{
    parts::parts,
    work::{Desk, Limits, Outcome},
};

/// How many seconds one has for its work before another may take it: longer than any has.
const TAKEN: i64 = 6 * 60 * 60;

/// Has architects work on a repository.
pub struct Run {
    /// A directory of it.
    pub directory: PathBuf,
    /// Where downloads are kept.
    pub cache: Cache,
    /// Who answers.
    pub endpoint: Endpoint,
    /// How much each piece of work may take.
    pub limits: Limits,
    /// How many work at once.
    pub parallel: usize,
}

/// A piece of work, as it waits for who has time.
#[derive(Serialize, Deserialize)]
struct Work {
    architect: String,
    part: Option<String>,
}

impl Run {
    /// Has those called `names` work, or all: each after those it waits for, one at a time where files are changed,
    /// and else at once. `told` hears what goes on.
    ///
    /// # Errors
    ///
    /// When there is none of that name, or the repository cannot be read. What goes wrong with one is in its
    /// outcome.
    pub fn work(&self, names: &[String], told: &(dyn Fn(&str) + Sync)) -> Result<Vec<Outcome>> {
        let team = Team::of(&self.directory, &self.cache)?;
        names.iter().try_for_each(|name| team.find(name).map(drop))?;
        let index = Index::open(&self.directory, &self.cache)?;
        let wanted = team.all().iter();
        let wanted = wanted.filter(|one| names.is_empty() || names.contains(&one.definition.name));
        let mut waves: Vec<Vec<&Architect>> = Vec::new();
        for one in wanted {
            let changes = |one: &Architect| !one.definition.writes.is_empty();
            match waves.last_mut() {
                Some(wave) if !changes(one) && !changes(wave[0]) => wave.push(one),
                _ => waves.push(vec![one]),
            }
        }
        let toolbox = Toolbox::new(Some(self.directory.clone()), self.cache.clone());
        let desk = Desk {
            endpoint: &self.endpoint,
            toolbox: &toolbox,
            folder: &index.folder,
            cache: &self.cache,
            limits: self.limits,
            told,
        };
        let mut outcomes = Vec::new();
        for wave in waves {
            outcomes.extend(self.wave(&index, desk, &wave)?);
        }
        Ok(outcomes)
    }

    /// Has all of `wave` work at once.
    fn wave(&self, index: &Index, desk: Desk, wave: &[&Architect]) -> Result<Vec<Outcome>> {
        // What an earlier run left is of nobody who still asks for it, and would be paid for.
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let queue = job::db::queue(&index.store, &format!("architects {now}"), TAKEN)?;
        for one in wave {
            let (name, all) = (&one.definition.name, one.definition.parts);
            let arch = Arch::find(&self.directory, &self.cache)?;
            let parts = if all { parts(arch.as_ref(), index)? } else { Vec::new() };
            // What it said of code that was another then.
            note::db::forget(&index.store, name)?;
            let whole = parts.is_empty().then_some(None);
            for part in parts.into_iter().map(Some).chain(whole) {
                job::db::add(&queue, &Work { architect: name.clone(), part })?;
            }
        }
        let outcomes = Mutex::new(Vec::new());
        let work = |who: usize| -> Result<()> {
            while let Some(job) = job::db::take(&queue, &who.to_string())? {
                let Work { architect, part } = job.work()?;
                let outcome = desk.work(&architect, part);
                // What it cost is spent: it is not for another to try.
                job.done()?;
                outcomes.lock().ok().context("another one failed")?.push(outcome);
            }
            Ok(())
        };
        // One for each thread, and none is ever taken over by one that waits for something else.
        let pool = ThreadPoolBuilder::new().num_threads(self.parallel.max(1)).build()?;
        pool.broadcast(|it| work(it.index())).into_iter().collect::<Result<()>>()?;
        let mut outcomes = outcomes.into_inner().ok().context("one failed")?;
        outcomes.sort_by(|a: &Outcome, b: &Outcome| {
            (&a.architect, &a.part).cmp(&(&b.architect, &b.part))
        });
        Ok(outcomes)
    }
}
