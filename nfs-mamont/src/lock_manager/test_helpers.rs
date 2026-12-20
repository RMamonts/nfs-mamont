use super::{LockMode, OffsetRange};
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{AcquireOutcome, LockConflict};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub(super) fn lock(
    owner: &'static str,
    start: u64,
    end: u64,
    mode: LockMode,
) -> super::store::active_lock::ActiveLock<&'static str> {
    super::store::active_lock::ActiveLock {
        owner,
        range: OffsetRange::bounded(start, end).unwrap(),
        mode,
    }
}

pub(super) fn unbounded_lock(
    owner: &'static str,
    start: u64,
    mode: LockMode,
) -> super::store::active_lock::ActiveLock<&'static str> {
    super::store::active_lock::ActiveLock { owner, range: OffsetRange::from_start(start), mode }
}

pub(super) struct CountingStore<S> {
    inner: S,
    acquire_calls: Arc<AtomicUsize>,
}

impl<S> CountingStore<S> {
    pub(super) fn new(inner: S) -> (Self, Arc<AtomicUsize>) {
        let acquire_calls = Arc::new(AtomicUsize::new(0));
        (Self { inner, acquire_calls: Arc::clone(&acquire_calls) }, acquire_calls)
    }
}

impl<S: LockStore> LockStore for CountingStore<S> {
    type Object = S::Object;
    type Owner = S::Owner;

    fn find_conflict(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Option<LockConflict<Self::Owner>> {
        self.inner.find_conflict(object, owner, range, mode)
    }

    fn is_covered(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> bool {
        self.inner.is_covered(object, owner, range, mode)
    }

    fn acquire(
        &mut self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> AcquireOutcome<Self::Owner> {
        let outcome = self.inner.acquire(object, owner, range, mode);
        if matches!(outcome, AcquireOutcome::Granted) {
            self.acquire_calls.fetch_add(1, Ordering::Relaxed);
        }
        outcome
    }

    fn unlock(&mut self, object: &Self::Object, owner: &Self::Owner, range: OffsetRange) {
        self.inner.unlock(object, owner, range);
    }

    fn remove_owner(&mut self, owner: &Self::Owner) {
        self.inner.remove_owner(owner);
    }
}
