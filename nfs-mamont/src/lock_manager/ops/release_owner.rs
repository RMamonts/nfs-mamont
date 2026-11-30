use crate::lock_manager::lock_owner::OwnerKey;
use crate::lock_manager::types::LockResult;

/// Protocol-independent interface for releasing all locks held by a given owner.
pub trait ReleaseOwner {
    /// Releases all active byte-range locks belonging to `owner` across all objects.
    fn release_owner(&mut self, owner: &OwnerKey) -> LockResult<()>;
}
