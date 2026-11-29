use crate::lock_manager::{
    file_id::ObjectId, lock_owner::OwnerKey, offset_range::OffsetRange, types::LockConflict,
    types::LockMode,
};

/// Indicates whether a lock is acquired normally or reclaimed after a server restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClaimKind {
    /// Standard lock acquisition outside crash recovery.
    Normal,
    /// Reclaiming a previously held lock during the server's grace period.
    Reclaim,
}

/// Request to acquire or update a byte-range lock on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcquireLockRequest<'a> {
    /// Target file system object.
    pub object: ObjectId,
    /// Lock owner requesting the range.
    pub owner: &'a OwnerKey,
    /// Byte range to lock.
    pub range: OffsetRange,
    /// Requested lock mode.
    pub mode: LockMode,
    /// Whether this request is a normal claim or a recovery reclaim.
    pub claim: ClaimKind,
}

/// Result of a byte-range lock acquisition attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquireResult {
    /// Lock was acquired or existing locks of the same owner were updated.
    Granted,
    /// Acquisition failed due to a conflicting lock held by another owner.
    Denied(LockConflict),
}

/// Protocol-independent interface for acquiring byte-range locks.
pub trait AcquireLock {
    /// Error type returned when the operation cannot be completed
    type Error;

    /// Attempts to acquire or update a byte-range lock for `request`.
    fn acquire(&mut self, request: AcquireLockRequest<'_>) -> Result<AcquireResult, Self::Error>;
}
