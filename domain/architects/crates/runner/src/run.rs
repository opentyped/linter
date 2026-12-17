use std::{
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use arch::Arch;
use futures::future::try_join_all;
use index::Index;
use serde::{Deserialize, Serialize};
use source::Cache;
use store::{job, note};
use team::Toolbox;
use team::{Architect, Team};

use crate::{
    Endpoint,
    parts::parts,
    watch::Told,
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
    pub async fn work(&self, names: &[String], told: Told) -> Result<Vec<Outcome>> {
        let team = Team::of(&self.directory, &self.cache)?;
        names.iter().try_for_each(|name| team.find(name).map(drop))?;
        let index = Index::open(&self.directory, &self.cache)?;
        let wanted = team.all().iter();
        let wanted = wanted.filter(|one| names.is_empty() || names.contains(&one.definition.name));
        let changes = |one: &Architect| !one.definition.writes.is_empty();
        // Who only says what is wrong says it of what the others left.
        let (first, last): (Vec<&Architect>, Vec<&Architect>) =
            wanted.partition(|one| changes(one));
        let mut waves: Vec<Vec<&Architect>> = Vec::new();
        for one in first.into_iter().chain(last) {
            match waves.last_mut() {
                Some(wave) if !changes(one) && !changes(wave[0]) => wave.push(one),
                _ => waves.push(vec![one]),
            }
        }
        let desk = Desk {
            model: self.endpoint.model()?,
            toolbox: Arc::new(Toolbox::new(Some(self.directory.clone()), self.cache.clone())),
            folder: index.folder.clone(),
            cache: self.cache.clone(),
            limits: self.limits,
            told,
        };
        let mut outcomes = Vec::new();
        for wave in waves {
            match self.wave(&index, &desk, &wave).await {
                Ok(more) => outcomes.extend(more),
                // What was done before is done, and paid for: it is told all the same.
                Err(error) => {
                    outcomes.extend(wave.iter().map(|one| {
                        Outcome::failed(&one.definition.name, None, format!("{error:#}"))
                    }));
                }
            }
        }
        Ok(outcomes)
    }

    /// Has all of `wave` work at once.
    async fn wave(&self, index: &Index, desk: &Desk, wave: &[&Architect]) -> Result<Vec<Outcome>> {
        // What an earlier run left is of nobody who still asks for it, and would be paid for.
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let queue = job::db::queue(&index.store, &format!("architects {now}"), TAKEN)?;
        let before = note::db::last(&index.store)?;
        for one in wave {
            let (name, all) = (&one.definition.name, one.definition.parts);
            let arch = Arch::find(&self.directory, &self.cache)?;
            let parts = if all { parts(arch.as_ref(), index)? } else { Vec::new() };
            let whole = parts.is_empty().then_some(None);
            for part in parts.into_iter().map(Some).chain(whole) {
                job::db::add(&queue, &Work { architect: name.clone(), part })?;
            }
        }
        let worker = async |who: usize| -> Result<Vec<Outcome>> {
            let mut outcomes = Vec::new();
            while let Some(job) = job::db::take(&queue, &who.to_string())? {
                let Work { architect, part } = job.work()?;
                outcomes.push(desk.work(architect, part).await);
                // What it cost is spent: it is not for another to try.
                job.done()?;
            }
            Ok(outcomes)
        };
        let mut outcomes = try_join_all((0..self.parallel.max(1)).map(worker)).await?.concat();
        // Who looked again at all of it said again what still holds; else what was said stays.
        for one in wave {
            let name = &one.definition.name;
            let mut own = outcomes.iter().filter(|it| it.architect == *name);
            if own.all(|it| it.trouble.is_none()) {
                note::db::forget(&index.store, name, before)?;
            }
        }
        outcomes.sort_by(|a, b| (&a.architect, &a.part).cmp(&(&b.architect, &b.part)));
        Ok(outcomes)
    }
}
