use crate::lock_manager::{LockMode, OffsetRange};

/// Active byte-range lock entry stored for a single file system object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveLock<Owner> {
    /// Owner holding this byte-range lock.
    pub owner: Owner,
    /// Locked byte range.
    pub range: OffsetRange,
    /// Lock mode (`Shared` or `Exclusive`).
    pub mode: LockMode,
}

impl<Owner> ActiveLock<Owner> {
    /// Returns `true` if this lock blocks a request from `owner` for `range` in `mode`.
    pub fn conflicts_with(&self, owner: &Owner, range: OffsetRange, mode: LockMode) -> bool
    where
        Owner: PartialEq,
    {
        self.owner != *owner
            && self.range.overlaps(&range)
            && self.mode.conflicts_with(mode)
    }

    /// Removes `cut` from this lock's range, returning up to two remaining locks
    /// `(left, right)` with the same owner and mode.
    pub fn subtract_range(&self, cut: OffsetRange) -> (Option<Self>, Option<Self>)
    where
        Owner: Clone,
    {
        let (left, right) = self.range.subtract(&cut);
        let to_lock = |range| Self {
            owner: self.owner.clone(),
            range,
            mode: self.mode,
        };
        (left.map(to_lock), right.map(to_lock))
    }

    /// Merges `other` with `self` if both have the same owner and mode,
    /// and their ranges overlap or are directly adjacent.
    pub fn try_merge(&self, other: &Self) -> Option<Self>
    where
        Owner: PartialEq + Clone,
    {
        if self.owner != other.owner || self.mode != other.mode {
            return None;
        }
        self.range.merge(&other.range).map(|range| Self {
            owner: self.owner.clone(),
            range,
            mode: self.mode,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lock(owner: &'static str, start: u64, end: u64, mode: LockMode) -> ActiveLock<&'static str> {
        ActiveLock {
            owner,
            range: OffsetRange::bounded(start, end).unwrap(),
            mode,
        }
    }

    #[test]
    fn conflicts_with_returns_false_for_same_owner() {
        let existing = lock("alice", 10, 20, LockMode::Exclusive);
        let req_range = OffsetRange::bounded(10, 20).unwrap();
        assert!(!existing.conflicts_with(&"alice", req_range, LockMode::Exclusive));
    }

    #[test]
    fn conflicts_with_returns_false_when_ranges_do_not_overlap() {
        let existing = lock("alice", 10, 20, LockMode::Exclusive);
        let req_range = OffsetRange::bounded(20, 30).unwrap();
        assert!(!existing.conflicts_with(&"bob", req_range, LockMode::Exclusive));
    }

    #[test]
    fn conflicts_with_returns_false_when_both_modes_are_shared() {
        let existing = lock("alice", 10, 20, LockMode::Shared);
        let req_range = OffsetRange::bounded(15, 25).unwrap();
        assert!(!existing.conflicts_with(&"bob", req_range, LockMode::Shared));
    }

    #[test]
    fn conflicts_with_returns_true_when_existing_is_exclusive_and_requested_is_shared() {
        let existing = lock("alice", 10, 20, LockMode::Exclusive);
        let req_range = OffsetRange::bounded(15, 25).unwrap();
        assert!(existing.conflicts_with(&"bob", req_range, LockMode::Shared));
    }

    #[test]
    fn conflicts_with_returns_true_when_existing_is_shared_and_requested_is_exclusive() {
        let existing = lock("alice", 10, 20, LockMode::Shared);
        let req_range = OffsetRange::bounded(15, 25).unwrap();
        assert!(existing.conflicts_with(&"bob", req_range, LockMode::Exclusive));
    }

    #[test]
    fn subtract_range_returns_unchanged_lock_when_cut_is_disjoint() {
        let existing = lock("alice", 10, 30, LockMode::Exclusive);
        let cut = OffsetRange::bounded(30, 40).unwrap();
        assert_eq!(existing.subtract_range(cut), (Some(existing), None));
    }

    #[test]
    fn subtract_range_returns_none_when_cut_covers_entire_lock() {
        let existing = lock("alice", 10, 30, LockMode::Exclusive);
        let cut = OffsetRange::bounded(5, 35).unwrap();
        assert_eq!(existing.subtract_range(cut), (None, None));
    }

    #[test]
    fn subtract_range_trims_left_edge_when_cut_overlaps_start() {
        let existing = lock("alice", 10, 30, LockMode::Shared);
        let cut = OffsetRange::bounded(5, 15).unwrap();
        assert_eq!(
            existing.subtract_range(cut),
            (None, Some(lock("alice", 15, 30, LockMode::Shared)))
        );
    }

    #[test]
    fn subtract_range_trims_right_edge_when_cut_overlaps_end() {
        let existing = lock("alice", 10, 30, LockMode::Shared);
        let cut = OffsetRange::bounded(25, 40).unwrap();
        assert_eq!(
            existing.subtract_range(cut),
            (Some(lock("alice", 10, 25, LockMode::Shared)), None)
        );
    }

    #[test]
    fn subtract_range_splits_lock_into_two_preserving_owner_and_mode() {
        let existing = lock("alice", 10, 30, LockMode::Exclusive);
        let cut = OffsetRange::bounded(15, 25).unwrap();
        assert_eq!(
            existing.subtract_range(cut),
            (
                Some(lock("alice", 10, 15, LockMode::Exclusive)),
                Some(lock("alice", 25, 30, LockMode::Exclusive)),
            )
        );
    }

    #[test]
    fn try_merge_returns_merged_lock_when_same_owner_and_mode_are_adjacent() {
        let a = lock("alice", 10, 20, LockMode::Shared);
        let b = lock("alice", 20, 30, LockMode::Shared);
        let expected = lock("alice", 10, 30, LockMode::Shared);
        assert_eq!(a.try_merge(&b), Some(expected.clone()));
        assert_eq!(b.try_merge(&a), Some(expected));
    }

    #[test]
    fn try_merge_returns_merged_lock_when_same_owner_and_mode_overlap() {
        let a = lock("alice", 10, 20, LockMode::Exclusive);
        let b = lock("alice", 15, 25, LockMode::Exclusive);
        let expected = lock("alice", 10, 25, LockMode::Exclusive);
        assert_eq!(a.try_merge(&b), Some(expected.clone()));
        assert_eq!(b.try_merge(&a), Some(expected));
    }

    #[test]
    fn try_merge_returns_none_when_owners_differ() {
        let a = lock("alice", 10, 20, LockMode::Shared);
        let b = lock("bob", 20, 30, LockMode::Shared);
        assert_eq!(a.try_merge(&b), None);
    }

    #[test]
    fn try_merge_returns_none_when_modes_differ() {
        let a = lock("alice", 10, 20, LockMode::Shared);
        let b = lock("alice", 20, 30, LockMode::Exclusive);
        assert_eq!(a.try_merge(&b), None);
    }

    #[test]
    fn try_merge_returns_none_when_ranges_are_disjoint() {
        let a = lock("alice", 10, 20, LockMode::Exclusive);
        let b = lock("alice", 25, 30, LockMode::Exclusive);
        assert_eq!(a.try_merge(&b), None);
    }
}