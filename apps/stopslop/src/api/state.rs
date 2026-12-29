use super::error::Error;
use download::Cache;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::Semaphore;
use toolbox::{
    Toolbox,
    activity::{Journal, Origin},
};

pub(crate) type Resources = utoipa_axum::router::OpenApiRouter<Arc<AppState>>;

/// Reads use independent snapshots. Writes and operations that rebuild the index run in order.
pub(super) enum Work {
    Read,
    Check,
    Serial,
}

pub(crate) struct AppState {
    pub directory: PathBuf,
    pub cache: Cache,
    pub tools: Toolbox,
    pub document: String,
    pub checks: arch::Checks,
    checking: Arc<Semaphore>,
    operations: Arc<Semaphore>,
    readers: Arc<Semaphore>,
}

impl AppState {
    pub(super) fn new(directory: PathBuf, cache: Cache, document: String) -> Self {
        let mut tools = Toolbox::new(Some(directory.clone()), cache.clone());
        tools.journal = Journal::new(Origin::Ui);
        Self {
            directory,
            cache,
            tools,
            document,
            checks: arch::Checks::default(),
            checking: Arc::new(Semaphore::new(1)),
            operations: Arc::new(Semaphore::new(1)),
            readers: Arc::new(Semaphore::new(4)),
        }
    }

    // The worker must retain exclusive access if the client disconnects during a write.
    pub(super) async fn blocking<T: Send + 'static>(
        self: Arc<Self>,
        work: Work,
        operation: impl FnOnce(&Self) -> anyhow::Result<T> + Send + 'static,
    ) -> Result<T, Error> {
        let permits = match work {
            Work::Read => &self.readers,
            Work::Check => &self.checking,
            Work::Serial => &self.operations,
        };
        let permit = Arc::clone(permits).acquire_owned().await.map_err(Error::from_cause)?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            operation(&self).map_err(Error::from_cause)
        })
        .await
        .map_err(Error::from_cause)?
    }
}

#[cfg(test)]
mod tests {
    use super::{AppState, Arc, Cache, Work};
    use std::sync::mpsc;
    use tokio::sync::oneshot;

    #[tokio::test]
    async fn reads_can_finish_while_a_project_check_is_running() -> anyhow::Result<()> {
        let state =
            Arc::new(AppState::new(std::env::current_dir()?, Cache::locate()?, String::new()));
        let (started, ready) = oneshot::channel();
        let (finish, wait) = mpsc::channel();
        let first = tokio::spawn(Arc::clone(&state).blocking(Work::Check, move |_| {
            assert!(started.send(()).is_ok());
            wait.recv()?;
            Ok(())
        }));
        ready.await?;
        let next = Arc::clone(&state).blocking(Work::Check, |_| Ok(()));
        tokio::pin!(next);
        let read = Arc::clone(&state).blocking(Work::Read, |_| Ok(()));
        tokio::select! {
            biased;
            _ = &mut next => panic!("a second check started before the first finished"),
            result = tokio::time::timeout(std::time::Duration::from_secs(2), read) => {
                assert!(result?.is_ok());
            }
        }
        finish.send(())?;
        assert!(first.await?.is_ok());
        assert!(next.await.is_ok());
        Ok(())
    }

    #[tokio::test]
    async fn disconnect_does_not_release_an_active_write() -> anyhow::Result<()> {
        let state =
            Arc::new(AppState::new(std::env::current_dir()?, Cache::locate()?, String::new()));
        let (started, ready) = oneshot::channel();
        let (finish, wait) = mpsc::channel();
        let request = tokio::spawn(Arc::clone(&state).blocking(Work::Serial, move |_| {
            assert!(started.send(()).is_ok());
            wait.recv()?;
            Ok(())
        }));
        ready.await?;
        request.abort();
        assert!(matches!(request.await, Err(error) if error.is_cancelled()));
        assert_eq!(state.operations.available_permits(), 0);
        finish.send(())?;
        let _permit = state.operations.acquire().await?;
        Ok(())
    }
}
