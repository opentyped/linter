//! The same work on many things, on every core.

use std::{
    panic::resume_unwind,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

/// What `work` makes of each of `items`, in their order. Each core has a state of its own, as
/// `start` makes it.
///
/// # Errors
///
/// With one that `start` or `work` had; which, when several had one, is not certain.
pub fn each<I: Sync, S, O: Send, E: Send>(
    items: &[I],
    start: impl Fn() -> Result<S, E> + Sync,
    work: impl Fn(&mut S, &I) -> Result<O, E> + Sync,
) -> Result<Vec<O>, E> {
    let cores = thread::available_parallelism().map_or(1, usize::from).min(items.len()).max(1);
    let next = AtomicUsize::new(0);
    let run = || -> Result<Vec<(usize, O)>, E> {
        let (mut state, mut done) = (start()?, Vec::new());
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else { return Ok(done) };
            done.push((at, work(&mut state, item)?));
        }
    };
    let mut done = Vec::with_capacity(items.len());
    thread::scope(|scope| -> Result<(), E> {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(run)).collect();
        for thread in threads {
            done.extend(thread.join().unwrap_or_else(|panic| resume_unwind(panic))?);
        }
        Ok(())
    })?;
    done.sort_unstable_by_key(|(at, _)| *at);
    Ok(done.into_iter().map(|(_, output)| output).collect())
}

#[cfg(test)]
mod tests {
    use super::each;

    #[test]
    fn keeps_the_order() {
        let items: Vec<u32> = (0..1000).collect();
        let twice = each(&items, || Ok::<_, ()>(2), |by, item| Ok(item * *by));
        assert_eq!(twice, Ok(items.iter().map(|item| item * 2).collect()));
        assert_eq!(
            each(&items, || Ok(()), |(), item| if *item == 9 { Err(9) } else { Ok(()) }),
            Err(9)
        );
        let none: [u32; 0] = [];
        assert_eq!(each(&none, || Ok::<_, ()>(()), |(), _| Ok(())), Ok(Vec::new()));
    }
}
