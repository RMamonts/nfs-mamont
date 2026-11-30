use crate::lock_manager::lock_owner::OwnerKey;
use crate::lock_manager::offset_range::OffsetRange;

/// Access mode requested or held for a byte-range lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LockMode {
    /// Shared (read) lock: compatible with other [`LockMode::Shared`] locks,
    /// conflicts with [`LockMode::Exclusive`].
    Shared,
    /// Exclusive (write) lock: conflicts with both [`LockMode::Shared`] and
    /// [`LockMode::Exclusive`] locks held by other owners.
    Exclusive,
}

/// Describes an existing lock that conflicts with a tested or requested lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockConflict {
    /// Byte range of the conflicting lock.
    pub range: OffsetRange,
    /// Mode of the conflicting lock.
    pub mode: LockMode,
    /// Owner holding the conflicting lock.
    pub owner: OwnerKey,
}

/// Unified error returned by byte-range lock manager operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockError {
    // TODO: Errors will be added as the implementation progresses.
}

pub type LockResult<T> = Result<T, LockError>;
