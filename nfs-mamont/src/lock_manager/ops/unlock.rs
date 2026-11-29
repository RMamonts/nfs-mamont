use crate::lock_manager::{
    file_id::ObjectId, lock_owner::OwnerKey, offset_range::OffsetRange,
};

/// Request to release a byte-range lock held by an owner on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnlockLockRequest<'a> {
    /// Target file system object.
    pub object: ObjectId,
    /// Owner releasing the lock.
    pub owner: &'a OwnerKey,
    /// Byte range to unlock (may cover a full lock or split an existing range).
    pub range: OffsetRange,
}

/// Protocol-independent interface for releasing byte-range locks.
pub trait UnlockLock {
    /// Error type returned when the unlock operation cannot be completed.
    type Error;

    /// Releases locks owned by `request.owner` overlapping `request.range`
    /// on `request.object`, splitting remaining parts if needed.
    fn unlock(&mut self, request: UnlockLockRequest<'_>) -> Result<(), Self::Error>;
}
