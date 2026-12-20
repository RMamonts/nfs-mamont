pub mod active_lock;
pub mod by_file_and_owner;

use crate::lock_manager::{AcquireOutcome, LockConflict, LockMode, OffsetRange};

/// Pluggable in-memory storage backend for [`super::manager::LockManager`].
///
/// The store owns the byte-range lock invariants: a backend must never keep
/// conflicting locks of different owners, and mutations must leave all of its
/// secondary indexes in sync.
pub trait LockStore {
    /// Key identifying a file system object.
    type Object;
    /// Key identifying a lock owner.
    type Owner: PartialEq + Clone;

    /// Returns the first lock held by another owner that conflicts with a
    /// request from `owner` for `range` in `mode`.
    fn find_conflict(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Option<LockConflict<Self::Owner>>;

    /// Returns `true` if `owner` already holds a lock with `mode` that covers
    /// the whole `range`.
    fn is_covered(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> bool;

    /// Acquires or updates a lock, returning whether anything was changed.
    ///
    /// A conflicting lock of another owner takes precedence over an already
    /// covered range, so this method revalidates the request even if a
    /// read-only check was performed earlier.
    fn acquire(
        &mut self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> AcquireOutcome<Self::Owner>;

    /// Removes `range` from all locks held by `owner` on `object`, trimming or
    /// splitting overlapping entries. No-op if the owner has no such locks.
    fn unlock(&mut self, object: &Self::Object, owner: &Self::Owner, range: OffsetRange);

    /// Removes all locks held by `owner` across all objects.
    fn remove_owner(&mut self, owner: &Self::Owner);
}

#[cfg(test)]
mod tests;
