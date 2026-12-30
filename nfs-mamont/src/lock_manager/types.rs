use crate::lock_manager::offset_range::OffsetRange;
use crate::lock_manager::store::active_lock::ActiveLock;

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

/// Details of an **existing** lock held by another owner that conflicts with
/// a `test` or `acquire` request.
///
/// This type describes the blocking lock already present in the store (not the
/// incoming request that was denied), and provides the information needed by
/// protocols such as NLMv4 (`nlm4_holder` in `NLMPROC4_TEST` replies).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockConflict<Owner> {
    /// Byte range currently locked by the conflicting owner.
    pub range: OffsetRange,
    /// Access mode of the existing conflicting lock.
    pub mode: LockMode,
    /// Owner holding the conflicting lock.
    pub owner: Owner,
}

/// Converts an internal [`ActiveLock`] stored for an object into the public
/// [`LockConflict`] view returned to callers when that existing lock blocks
/// an incoming request.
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

/// Result of an acquire request handled by a lock store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquireOutcome<Owner> {
    /// The lock was acquired or updated.
    Granted,
    /// The owner already held a covering lock, so nothing changed.
    Noop,
    /// Another owner's lock conflicts with the request.
    Denied(LockConflict<Owner>),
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
