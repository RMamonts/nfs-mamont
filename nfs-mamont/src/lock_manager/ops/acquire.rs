use crate::lock_manager::types::LockResult;
use crate::lock_manager::{LockConflict, LockMode, OffsetRange};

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
pub struct AcquireLockRequest<'a, Object, Owner> {
    /// Target file system object.
    pub object: &'a Object,
    /// Lock owner requesting the range.
    pub owner: &'a Owner,
    /// Byte range to lock.
    pub range: OffsetRange,
    /// Requested lock mode.
    pub mode: LockMode,
    /// Whether this request is a normal claim or a recovery reclaim.
    pub claim: ClaimKind,
}

/// Result of a byte-range lock acquisition attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquireResult<Owner> {
    /// Lock was acquired or existing locks of the same owner were updated.
    Granted,
    /// Acquisition failed due to a conflicting lock held by another owner.
    Denied(LockConflict<Owner>),
}

/// Protocol-independent interface for acquiring byte-range locks.
#[trait_variant::make(Send)]
pub trait AcquireLock<Object, Owner> {
    /// Attempts to acquire or update a byte-range lock for `request`.
    async fn acquire(
        &mut self,
        request: AcquireLockRequest<'_, Object, Owner>,
    ) -> LockResult<AcquireResult<Owner>>;
}
