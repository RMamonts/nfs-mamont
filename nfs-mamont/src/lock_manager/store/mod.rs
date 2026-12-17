pub mod active_lock;
pub mod by_file_and_owner;

use crate::lock_manager::store::active_lock::ActiveLock;

/// Pluggable in-memory storage backend for [`super::manager::LockManager`].
pub trait LockStore {
    /// Key identifying a file system object.
    type Object;
    /// Key identifying a lock owner.
    type Owner;

    /// Returns active locks currently stored for `object`.
    fn locks_for_object(&self, object: &Self::Object) -> &[ActiveLock<Self::Owner>];

    /// Replaces the active lock set for `object` and keeps secondary indexes in sync.
    fn replace_object_locks(&mut self, object: &Self::Object, locks: Vec<ActiveLock<Self::Owner>>);

    /// Mutates the active lock list for `object` in place and keeps secondary
    /// indexes in sync after `modify` returns or unwinds.
    fn modify_object_locks<R>(
        &mut self,
        object: &Self::Object,
        modify: impl FnOnce(&mut Vec<ActiveLock<Self::Owner>>) -> R,
    ) -> R;

    /// Removes all locks held by `owner` across all objects.
    fn remove_owner(&mut self, owner: &Self::Owner);
}
