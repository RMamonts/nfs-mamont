use super::store::active_lock::ActiveLock;
use super::{LockMode, OffsetRange};
use crate::lock_manager::store::LockStore;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub(super) fn lock(
    owner: &'static str,
    start: u64,
    end: u64,
    mode: LockMode,
) -> ActiveLock<&'static str> {
    ActiveLock { owner, range: OffsetRange::bounded(start, end).unwrap(), mode }
}

pub(super) fn unbounded_lock(
    owner: &'static str,
    start: u64,
    mode: LockMode,
) -> ActiveLock<&'static str> {
    ActiveLock { owner, range: OffsetRange::from_start(start), mode }
}

pub(super) struct CountingStore<S> {
    inner: S,
    replace_calls: Arc<AtomicUsize>,
}

impl<S> CountingStore<S> {
    pub(super) fn new(inner: S) -> (Self, Arc<AtomicUsize>) {
        let replace_calls = Arc::new(AtomicUsize::new(0));
        (Self { inner, replace_calls: Arc::clone(&replace_calls) }, replace_calls)
    }
}

impl<S: LockStore> LockStore for CountingStore<S> {
    type Object = S::Object;
    type Owner = S::Owner;

    fn locks_for_object(&self, object: &Self::Object) -> &[ActiveLock<Self::Owner>] {
        self.inner.locks_for_object(object)
    }

    fn replace_object_locks(&mut self, object: &Self::Object, locks: Vec<ActiveLock<Self::Owner>>) {
        self.replace_calls.fetch_add(1, Ordering::Relaxed);
        self.inner.replace_object_locks(object, locks);
    }

    fn remove_owner(&mut self, owner: &Self::Owner) {
        self.inner.remove_owner(owner);
    }
}
