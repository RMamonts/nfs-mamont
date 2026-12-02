use tokio::sync::RwLock;

/// Concurrent byte-range lock manager over a pluggable [`LockStore`].
#[derive(Debug)]
pub struct LockManager<S> {
    store: RwLock<S>,
}

impl<S: Default> Default for LockManager<S> {
    fn default() -> Self {
        Self::new(S::default())
    }
}

impl<S> LockManager<S> {
    /// Creates a lock manager wrapping `store`.
    pub fn new(store: S) -> Self {
        Self {
            store: RwLock::new(store),
        }
    }
}