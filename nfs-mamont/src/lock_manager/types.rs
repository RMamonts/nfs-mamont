use crate::lock_manager::offset_range::OffsetRange;
use crate::lock_manager::store::active_lock::ActiveLock;

/// Describes an existing lock that conflicts with a tested or requested lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockConflict<Owner> {
    /// Byte range of the conflicting lock.
    pub range: OffsetRange,
    /// Mode of the conflicting lock.
    pub mode: LockMode,
    /// Owner holding the conflicting lock.
    pub owner: Owner,
}

impl<Owner> From<ActiveLock<Owner>> for LockConflict<Owner> {
    fn from(lock: ActiveLock<Owner>) -> Self {
        LockConflict { range: lock.range, mode: lock.mode, owner: lock.owner }
    }
}

impl<Owner: Clone> From<&ActiveLock<Owner>> for LockConflict<Owner> {
    fn from(lock: &ActiveLock<Owner>) -> Self {
        LockConflict { owner: lock.owner.clone(), range: lock.range, mode: lock.mode }
    }
}

/// Unified error returned by byte-range lock manager operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockError {
    // TODO: Errors will be added as the implementation progresses.
}

pub type LockResult<T> = Result<T, LockError>;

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

impl LockMode {
    /// Returns `true` if `self` and `other` cannot be held concurrently
    /// by different owners on overlapping ranges.
    pub fn conflicts_with(self, other: Self) -> bool {
        matches!((self, other), (Self::Exclusive, _) | (_, Self::Exclusive))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicts_with_returns_false_for_two_shared_modes() {
        assert!(!LockMode::Shared.conflicts_with(LockMode::Shared));
    }

    #[test]
    fn conflicts_with_returns_true_when_self_is_exclusive_and_other_is_shared() {
        assert!(LockMode::Exclusive.conflicts_with(LockMode::Shared));
    }

    #[test]
    fn conflicts_with_returns_true_when_self_is_shared_and_other_is_exclusive() {
        assert!(LockMode::Shared.conflicts_with(LockMode::Exclusive));
    }

    #[test]
    fn conflicts_with_returns_true_for_two_exclusive_modes() {
        assert!(LockMode::Exclusive.conflicts_with(LockMode::Exclusive));
    }
}
