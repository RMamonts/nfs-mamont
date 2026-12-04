use tokio::sync::RwLock;

use crate::lock_manager::object_locks::ObjectLocks;
use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::ops::release_owner::ReleaseOwner;
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::ops::unlock::{UnlockLock, UnlockLockRequest};
use crate::lock_manager::store::LockStore;
use crate::lock_manager::types::LockResult;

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
            Some(conflict) => TestResult::Conflict(conflict.into()),
            None => TestResult::Available,
        };

        Ok(result)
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
    ) -> LockResult<AcquireResult<S::Owner>> {
        // Grace-period reclaim semantics are not enforced yet
        let _ = request.claim;

        let mut store = self.store.write().await;
        let mut locks = ObjectLocks::from(store.locks_for_object(request.object)?);

        match locks.try_insert(request.owner, request.range, request.mode) {
            Ok(()) => {
                store.replace_object_locks(request.object, locks.into_vec())?;
                Ok(AcquireResult::Granted)
            }
            Err(conflict) => Ok(AcquireResult::Denied(conflict.into())),
        }
    }
}

impl<S> UnlockLock<S::Object, S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Object: Sync,
    S::Owner: PartialEq + Clone + Sync,
{
    async fn unlock(&self, request: UnlockLockRequest<'_, S::Object, S::Owner>) -> LockResult<()> {
        let mut store = self.store.write().await;
        let mut locks = ObjectLocks::from(store.locks_for_object(request.object)?);

        locks.remove_range(request.owner, request.range);
        store.replace_object_locks(request.object, locks.into_vec())?;

        Ok(())
    }
}

impl<S> ReleaseOwner<S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Owner: Sync,
{
    async fn release_owner(&self, owner: &S::Owner) -> LockResult<()> {
        self.store.write().await.remove_owner(owner)
    }
}

#[cfg(test)]
impl<S: LockStore> LockManager<S> {
    pub(super) async fn stored_locks(
        &self,
        object: &S::Object,
    ) -> Vec<super::store::active_lock::ActiveLock<S::Owner>> {
        self.store.read().await.locks_for_object(object).unwrap()
    }
}
