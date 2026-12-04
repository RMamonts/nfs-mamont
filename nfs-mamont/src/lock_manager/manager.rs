use tokio::sync::RwLock;

use crate::lock_manager::object_locks::ObjectLocks;
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::store::LockStore;
use crate::lock_manager::types::LockResult;
use crate::lock_manager::LockConflict;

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
        Self { store: RwLock::new(store) }
    }
}

impl<S> TestLock<S::Object, S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Object: Sync,
    S::Owner: PartialEq + Clone + Sync,
{
    async fn test(
        &self,
        request: TestLockRequest<'_, S::Object, S::Owner>,
    ) -> LockResult<TestResult<S::Owner>> {
        let store = self.store.read().await;
        let locks = ObjectLocks::from(store.locks_for_object(request.object)?);

        let result = match locks.find_conflict(request.owner, request.range, request.mode) {
            Some(conflict) => TestResult::Conflict(LockConflict {
                owner: conflict.owner.clone(),
                range: conflict.range,
                mode: conflict.mode,
            }),
            None => TestResult::Available,
        };

        Ok(result)
    }
}
