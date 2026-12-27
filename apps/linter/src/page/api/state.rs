use super::error::Error;
use download::Cache;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::Semaphore;
use toolbox::Toolbox;

pub(crate) type Resources = utoipa_axum::router::OpenApiRouter<Arc<AppState>>;

pub(crate) struct AppState {
    pub directory: PathBuf,
    pub cache: Cache,
    pub tools: Toolbox,
    pub document: String,
    operations: Arc<Semaphore>,
}

impl AppState {
    pub(super) fn new(directory: PathBuf, cache: Cache, document: String) -> Self {
        let tools = Toolbox::new(Some(directory.clone()), cache.clone());
        Self { directory, cache, tools, document, operations: Arc::new(Semaphore::new(1)) }
    }

    // The worker must retain exclusive access if the client disconnects during a write.
    pub(super) async fn blocking<T: Send + 'static>(
        self: Arc<Self>,
        operation: impl FnOnce(&Self) -> anyhow::Result<T> + Send + 'static,
    ) -> Result<T, Error> {
        let permit =
            Arc::clone(&self.operations).acquire_owned().await.map_err(Error::from_cause)?;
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
    use super::{AppState, Arc, Cache};
    use std::sync::mpsc;
    use tokio::sync::oneshot;

    #[tokio::test]
    async fn disconnect_does_not_release_an_active_write() -> anyhow::Result<()> {
        let state =
            Arc::new(AppState::new(std::env::current_dir()?, Cache::locate()?, String::new()));
        let (started, ready) = oneshot::channel();
        let (finish, wait) = mpsc::channel();
        let request = tokio::spawn(Arc::clone(&state).blocking(move |_| {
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
