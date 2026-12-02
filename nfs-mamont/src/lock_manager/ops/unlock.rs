use crate::lock_manager::offset_range::OffsetRange;
use crate::lock_manager::types::LockResult;

/// Request to release a byte-range lock held by an owner on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnlockLockRequest<'a, Owner, Object> {
    /// Target file system object.
    pub object: &'a Object,
    /// Owner releasing the lock.
    pub owner: &'a Owner,
    /// Byte range to unlock (may cover a full lock or split an existing range).
    pub range: OffsetRange,
}

/// Protocol-independent interface for releasing byte-range locks.
#[trait_variant::make(Send)]
pub trait UnlockLock<Owner, Object> {
    /// Releases locks owned by `request.owner` overlapping `request.range`
    /// on `request.object`, splitting remaining parts if needed.
    async fn unlock(&mut self, request: UnlockLockRequest<'_, Owner, Object>) -> LockResult<()>;
}
