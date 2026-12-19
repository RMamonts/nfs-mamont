use tokio::sync::RwLock;

use crate::lock_manager::object_locks::ObjectLocks;
use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::ops::release_owner::ReleaseOwner;
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::ops::unlock::{UnlockLock, UnlockLockRequest};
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
        match ObjectLocks::find_conflict_in(
            store.locks_for_object(request.object),
            request.owner,
            request.range,
            request.mode,
        ) {
            Some(conflict) => TestResult::Conflict(conflict.into()),
            None => TestResult::Available,
        }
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
        let current = store.locks_for_object(request.object);

        if let Some(conflict) =
            ObjectLocks::find_conflict_in(current, request.owner, request.range, request.mode)
        {
            return AcquireResult::Denied(conflict.into());
        }

        if ObjectLocks::is_covered_in(current, request.owner, request.range, request.mode) {
            return AcquireResult::Granted;
        }

        let mut locks = ObjectLocks::from(current.to_vec());
        match locks.try_insert(request.owner, request.range, request.mode) {
            Ok(()) => {
                store.modify_object_locks(request.object, |slot| *slot = locks.into_vec());
                AcquireResult::Granted
            }
            Err(conflict) => AcquireResult::Denied(conflict.into()),
        }
    }
}

impl<S> UnlockLock<S::Object, S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Object: Sync,
    S::Owner: PartialEq + Clone + Sync,
{
    async fn unlock(&self, request: UnlockLockRequest<'_, S::Object, S::Owner>) {
        let mut store = self.store.write().await;
        let current = store.locks_for_object(request.object);

        if !ObjectLocks::has_overlapping_in(current, request.owner, request.range) {
            return;
        }

        let mut locks = ObjectLocks::from(current.to_vec());
        locks.remove_range(request.owner, request.range);
        store.modify_object_locks(request.object, |slot| *slot = locks.into_vec());
    }
}

impl<S> ReleaseOwner<S::Owner> for LockManager<S>
where
    S: LockStore + Send + Sync,
    S::Owner: Sync,
{
    async fn release_owner(&self, owner: &S::Owner) {
        self.store.write().await.remove_owner(owner)
    }
}

#[cfg(test)]
impl<S: LockStore> LockManager<S>
where
    S::Owner: Clone,
{
    pub(super) async fn stored_locks(
        &self,
        object: &S::Object,
    ) -> Vec<super::store::active_lock::ActiveLock<S::Owner>> {
        self.store.read().await.locks_for_object(object).to_vec()
    }
}
