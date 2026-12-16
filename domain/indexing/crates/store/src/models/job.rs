//! Work to be done, by whoever has time: several programs may take from one queue, and each job is
//! taken once.

use anyhow::Result;
use serde::de::DeserializeOwned;

/// One, taken. It is for another to take when it was not done in time.
pub struct Job(honker::Job);

/// Those of one kind, in the order they came.
pub struct Queue(honker::Queue);

impl Job {
    /// What is to be done.
    ///
    /// # Errors
    ///
    /// When it is of another kind.
    pub fn work<T: DeserializeOwned>(&self) -> Result<T> {
        Ok(self.0.payload_as()?)
    }

    /// Says that it is done; whether it still was this one's to do.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn done(&self) -> Result<bool> {
        Ok(self.0.ack()?)
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use honker::{Database, EnqueueOpts, QueueOpts};
    use serde::Serialize;

    use super::{Job, Queue};
    use crate::Store;

    /// The queue called `name`, whose jobs are done within `seconds` of being taken, or given up.
    ///
    /// # Errors
    ///
    /// When the store cannot be opened for that.
    pub fn queue(store: &Store, name: &str, seconds: i64) -> Result<Queue> {
        let options = QueueOpts { visibility_timeout_s: seconds, ..QueueOpts::default() };
        Ok(Queue(Database::open(&store.path)?.queue(name, options)))
    }

    /// Adds `work` to `queue`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn add(queue: &Queue, work: &impl Serialize) -> Result<()> {
        Ok(queue.0.enqueue(work, EnqueueOpts::default()).map(|_| ())?)
    }

    /// Takes the next of `queue` for the one called `who`; nothing when there is none.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn take(queue: &Queue, who: &str) -> Result<Option<Job>> {
        Ok(queue.0.claim_one(who)?.map(Job))
    }
}
