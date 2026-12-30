use tokio::sync::RwLock;

use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::ops::release_owner::ReleaseOwner;
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::ops::unlock::{UnlockLock, UnlockLockRequest};
use crate::lock_manager::store::LockStore;
use crate::lock_manager::AcquireOutcome;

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
        match store.find_conflict(request.object, request.owner, request.range, request.mode) {
            Some(conflict) => TestResult::Conflict(conflict),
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
        match store.acquire(request.object, request.owner, request.range, request.mode) {
            AcquireOutcome::Granted | AcquireOutcome::Noop => AcquireResult::Granted,
            AcquireOutcome::Denied(conflict) => AcquireResult::Denied(conflict),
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
        self.store.write().await.unlock(request.object, request.owner, request.range);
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
impl<Object, Owner> LockManager<super::store::by_file_and_owner::ByFileAndOwnerStore<Object, Owner>>
where
    Object: Eq + std::hash::Hash + Clone,
    Owner: Eq + std::hash::Hash + Clone,
{
    pub(super) async fn stored_locks(
        &self,
        object: &Object,
    ) -> Vec<super::store::active_lock::ActiveLock<Owner>> {
        self.store.read().await.locks_for_object(object).to_vec()
    }
}
