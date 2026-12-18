use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

/// When a burst of changes is over: when nothing more came for a while, or it went on for too long.
pub(crate) struct Debounce {
    /// How long nothing has to come.
    quiet: Duration,
    /// How long it is waited for that at most.
    longest: Duration,
}

impl Debounce {
    /// That of the code: who saves many files does so at once, and something may always be written, as what a
    /// build makes.
    pub(crate) const CODE: Self =
        Self { quiet: Duration::from_millis(200), longest: Duration::from_secs(1) };

    /// What else comes on `changes` until the burst is over; none when nothing says what changes any more.
    pub(crate) fn settle<T>(&self, changes: &Receiver<T>) -> Option<Vec<T>> {
        let (mut more, end) = (Vec::new(), Instant::now() + self.longest);
        // Never past the end: who writes all the time holds it back no further.
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            match changes.recv_timeout(left.min(self.quiet)) {
                Ok(next) => more.push(next),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
        Some(more)
    }
}
