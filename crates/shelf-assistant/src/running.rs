//! Running requests — lets a Stop button reach the request it belongs to, by
//! the ID the interface gave it.

use std::collections::HashMap;
use std::future::pending;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot::{Sender, channel};

#[derive(Default)]
pub struct RunningRequests {
    stops: Mutex<HashMap<String, Sender<()>>>,
}

impl RunningRequests {
    /// Gives back a future that ends if this request is stopped, and never otherwise.
    pub fn start(&self, id: &str) -> impl Future<Output = ()> + Send + use<> {
        let (stop, stopped) = channel();
        self.stops().insert(id.to_owned(), stop);
        async {
            // An error only means that the request was forgotten first.
            if stopped.await.is_err() {
                pending::<()>().await;
            }
        }
    }

    /// Forgets a request that's over.
    pub fn finish(&self, id: &str) {
        self.stops().remove(id);
    }

    /// Does nothing if that request is already over.
    pub fn stop(&self, id: &str) {
        if let Some(stop) = self.stops().remove(id) {
            // It can finish at the same moment, and then nobody is listening.
            let _ = stop.send(());
        }
    }

    fn stops(&self) -> MutexGuard<'_, HashMap<String, Sender<()>>> {
        self.stops.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::RunningRequests;

    async fn is_stopped(stopped: impl Future<Output = ()>) -> bool {
        tokio::select! {
            biased;
            () = stopped => true,
            () = tokio::task::yield_now() => false,
        }
    }

    #[tokio::test]
    async fn stop_reaches_only_the_request_it_names() {
        let requests = RunningRequests::default();
        let first = requests.start("first");
        let second = requests.start("second");
        requests.stop("second");
        assert!(!is_stopped(first).await);
        assert!(is_stopped(second).await);
    }

    #[tokio::test]
    async fn a_finished_request_is_forgotten_without_being_stopped() {
        let requests = RunningRequests::default();
        let stopped = requests.start("one");
        requests.finish("one");
        assert!(!is_stopped(stopped).await);
        requests.stop("one");
        assert!(!is_stopped(requests.start("one")).await);
        requests.finish("one");
        assert!(requests.stops().is_empty());
    }
}
