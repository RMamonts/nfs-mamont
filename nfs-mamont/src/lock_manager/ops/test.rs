use crate::lock_manager::{
    file_id::ObjectId, lock_owner::OwnerKey, offset_range::OffsetRange, types::LockConflict,
    types::LockMode,
};

/// Request to check whether a byte-range lock conflicts with existing locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestLockRequest<'a> {
    /// Target file system object.
    pub object: ObjectId,
    /// Owner performing the check.
    pub owner: &'a OwnerKey,
    /// Byte range being tested.
    pub range: OffsetRange,
    /// Requested lock mode.
    pub mode: LockMode,
}

/// Outcome of a lock conflict check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestResult {
    /// No conflicting lock prevents acquiring the requested range and mode.
    Available,
    /// A conflicting lock exists.
    Conflict(LockConflict),
}

/// Protocol-independent interface for testing byte-range lock availability.
pub trait TestLock {
    /// Error type returned when the check cannot be performed
    /// (for example, manager state or storage error).
    type Error;

    /// Checks whether a lock with `request` would conflict with existing locks.
    fn test(&self, request: TestLockRequest<'_>) -> Result<TestResult, Self::Error>;
}
