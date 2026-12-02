use crate::lock_manager::types::LockResult;
use crate::lock_manager::{LockConflict, LockMode, OffsetRange};

/// Request to check whether a byte-range lock conflicts with existing locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestLockRequest<'a, Owner, Object> {
    /// Target file system object.
    pub object: &'a Object,
    /// Owner performing the check.
    pub owner: &'a Owner,
    /// Byte range being tested.
    pub range: OffsetRange,
    /// Requested lock mode.
    pub mode: LockMode,
}

/// Outcome of a lock conflict check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestResult<Owner> {
    /// No conflicting lock prevents acquiring the requested range and mode.
    Available,
    /// A conflicting lock exists.
    Conflict(LockConflict<Owner>),
}

/// Protocol-independent interface for testing byte-range lock availability.
#[trait_variant::make(Send)]
pub trait TestLock<Owner, Object> {
    /// Checks whether a lock with `request` would conflict with existing locks.
    async fn test(
        &self,
        request: TestLockRequest<'_, Owner, Object>,
    ) -> LockResult<TestResult<Owner>>;
}
