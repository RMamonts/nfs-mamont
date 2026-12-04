use tokio::sync::RwLock;

use crate::lock_manager::object_locks::ObjectLocks;
use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::store::LockStore;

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
    ) -> TestResult<S::Owner> {
        let store = self.store.read().await;
        let locks = ObjectLocks::from(store.locks_for_object(request.object));

        let result = match locks.find_conflict(request.owner, request.range, request.mode) {
            Some(conflict) => TestResult::Conflict(conflict.into()),
            None => TestResult::Available,
        };

        result
    }
}

impl<S> AcquireLock<S::Object, S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Object: Sync,
    S::Owner: PartialEq + Clone + Sync,
{
    async fn acquire(
        &self,
        request: AcquireLockRequest<'_, S::Object, S::Owner>,
    ) -> AcquireResult<S::Owner> {
        let mut store = self.store.write().await;
        let mut locks = ObjectLocks::from(store.locks_for_object(request.object));

        match locks.try_insert(request.owner, request.range, request.mode) {
            Ok(()) => {
                store.replace_object_locks(request.object, locks.into_vec());
                AcquireResult::Granted
            }
            Err(conflict) => AcquireResult::Denied(conflict.into()),
        }
    }
}

#[cfg(test)]
impl<S: LockStore> LockManager<S> {
    pub(super) async fn stored_locks(
        &self,
        object: &S::Object,
    ) -> Vec<super::store::active_lock::ActiveLock<S::Owner>> {
        self.store.read().await.locks_for_object(object)
    }
}
