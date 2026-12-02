pub mod by_file_and_owner;

pub use by_file_and_owner::ByFileAndOwnerStore;

use crate::lock_manager::{LockMode, OffsetRange};
use crate::lock_manager::types::LockResult;

/// Active byte-range lock entry stored for a single file system object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveLock<Owner> {
    /// Owner holding this byte-range lock.
    pub owner: Owner,
    /// Locked byte range.
    pub range: OffsetRange,
    /// Lock mode (`Shared` or `Exclusive`).
    pub mode: LockMode,
}

/// Pluggable in-memory storage backend for [`crate::lock_manager::LockManager`].
pub trait LockStore {
    /// Key identifying a file system object.
    type Object;
    /// Key identifying a lock owner.
    type Owner;

    /// Returns active locks currently stored for `object`.
    fn locks_for_object(&self, object: &Self::Object) -> LockResult<Vec<ActiveLock<Self::Owner>>>;

    /// Replaces the active lock set for `object` and keeps secondary indexes in sync.
    fn replace_object_locks(
        &mut self,
        object: &Self::Object,
        locks: Vec<ActiveLock<Self::Owner>>,
    ) -> LockResult<()>;

    /// Removes all locks held by `owner` across all objects.
    fn remove_owner(&mut self, owner: &Self::Owner) -> LockResult<()>;
}