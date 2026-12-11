use super::store::active_lock::ActiveLock;
use super::{LockMode, OffsetRange};

/// Collection of active byte-range locks for a single object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ObjectLocks<Owner>(Vec<ActiveLock<Owner>>);

impl<Owner> Default for ObjectLocks<Owner> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<Owner> From<Vec<ActiveLock<Owner>>> for ObjectLocks<Owner> {
    fn from(locks: Vec<ActiveLock<Owner>>) -> Self {
        Self(locks)
    }
}

impl<Owner> ObjectLocks<Owner> {
    /// Consumes the collection and returns the underlying lock entries.
    pub(super) fn into_vec(self) -> Vec<ActiveLock<Owner>> {
        self.0
    }

    /// Returns `true` if `locks` already contains a lock for `owner` with `mode`
    /// that completely covers `range`.
    pub(super) fn is_covered_in(
        locks: &[ActiveLock<Owner>],
        owner: &Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> bool
    where
        Owner: PartialEq,
    {
        locks.iter().any(|lock| {
            &lock.owner == owner && lock.mode == mode && lock.range.contains_range(&range)
        })
    }

    /// Returns `true` if `locks` contains any lock of `owner` overlapping `range`.
    pub(super) fn has_overlapping_in(
        locks: &[ActiveLock<Owner>],
        owner: &Owner,
        range: OffsetRange,
    ) -> bool
    where
        Owner: PartialEq,
    {
        locks.iter().any(|lock| &lock.owner == owner && lock.range.overlaps(&range))
    }

    /// Returns the first active lock in `locks` that conflicts with a request
    /// from `owner` for `range` in `mode`, if any.
    pub(super) fn find_conflict_in<'a>(
        locks: &'a [ActiveLock<Owner>],
        owner: &Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Option<&'a ActiveLock<Owner>>
    where
        Owner: PartialEq,
    {
        locks.iter().find(|lock| lock.conflicts_with(owner, range, mode))
    }

    /// Returns the first active lock that conflicts with a request from `owner`
    /// for `range` in `mode`, if any.
    pub(super) fn find_conflict(
        &self,
        owner: &Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Option<&ActiveLock<Owner>>
    where
        Owner: PartialEq,
    {
        Self::find_conflict_in(&self.0, owner, range, mode)
    }

    /// Removes `range` from all active locks held by `owner`, trimming or splitting
    /// overlapping entries while leaving other owners untouched.
    pub(super) fn remove_range(&mut self, owner: &Owner, range: OffsetRange)
    where
        Owner: PartialEq + Clone,
    {
        let existing = std::mem::take(&mut self.0);
        let mut next = Vec::with_capacity(existing.len());

        for lock in existing {
            if &lock.owner != owner || !lock.range.overlaps(&range) {
                next.push(lock);
                continue;
            }

            let (left, right) = lock.subtract_range(range);
            if let Some(left) = left {
                next.push(left);
            }
            if let Some(right) = right {
                next.push(right);
            }
        }

        self.0 = next;
    }

    /// Inserts a lock for `owner` over `range` in `mode`, returning the first
    /// conflicting lock of another owner without mutating the collection.
    ///
    /// Overlapping entries of the same `owner` are trimmed or split (handling
    /// upgrades and downgrades), and adjacent or overlapping entries with the
    /// same `owner` and `mode` are merged.
    pub(super) fn try_insert(
        &mut self,
        owner: &Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Result<(), ActiveLock<Owner>>
    where
        Owner: PartialEq + Clone,
    {
        if let Some(conflict) = self.find_conflict(owner, range, mode) {
            return Err(conflict.clone());
        }

        if Self::is_covered_in(&self.0, owner, range, mode) {
            return Ok(());
        }

        self.remove_range(owner, range);

        let mut candidate = ActiveLock { owner: owner.clone(), range, mode };

        let existing = std::mem::take(&mut self.0);
        let mut next = Vec::with_capacity(existing.len() + 1);

        for lock in existing {
            if let Some(merged) = candidate.try_merge(&lock) {
                candidate = merged;
            } else {
                next.push(lock);
            }
        }

        next.push(candidate);
        self.0 = next;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock_manager::test_helpers::{lock, unbounded_lock};

    #[test]
    fn is_covered_in_returns_true_when_same_owner_and_mode_cover_subrange() {
        let locks = [lock("alice", 10, 30, LockMode::Shared)];

        assert!(ObjectLocks::is_covered_in(
            &locks,
            &"alice",
            OffsetRange::bounded(15, 25).unwrap(),
            LockMode::Shared,
        ));
    }

    #[test]
    fn is_covered_in_returns_false_when_same_owner_holds_different_mode() {
        let locks = [lock("alice", 10, 30, LockMode::Shared)];

        assert!(!ObjectLocks::is_covered_in(
            &locks,
            &"alice",
            OffsetRange::bounded(15, 25).unwrap(),
            LockMode::Exclusive,
        ));
    }

    #[test]
    fn is_covered_in_returns_false_when_only_other_owner_covers_range() {
        let locks = [lock("bob", 0, 100, LockMode::Shared)];

        assert!(!ObjectLocks::is_covered_in(
            &locks,
            &"alice",
            OffsetRange::bounded(10, 20).unwrap(),
            LockMode::Shared,
        ));
    }

    #[test]
    fn has_overlapping_in_returns_false_for_adjacent_lock_of_same_owner() {
        let locks = [lock("alice", 0, 10, LockMode::Exclusive)];

        assert!(!ObjectLocks::has_overlapping_in(
            &locks,
            &"alice",
            OffsetRange::bounded(10, 20).unwrap(),
        ));
    }

    #[test]
    fn has_overlapping_in_returns_false_when_only_other_owner_overlaps() {
        let locks = [lock("bob", 0, 20, LockMode::Exclusive)];

        assert!(!ObjectLocks::has_overlapping_in(
            &locks,
            &"alice",
            OffsetRange::bounded(5, 15).unwrap(),
        ));
    }

    #[test]
    fn find_conflict_in_returns_none_for_empty_slice() {
        let locks: &[ActiveLock<&str>] = &[];
        let req_range = OffsetRange::bounded(0, 10).unwrap();

        assert_eq!(
            ObjectLocks::find_conflict_in(locks, &"alice", req_range, LockMode::Exclusive),
            None
        );
    }

    #[test]
    fn find_conflict_in_returns_none_when_slice_has_only_compatible_locks() {
        let locks = [
            lock("a", 0, 20, LockMode::Exclusive),
            lock("b", 0, 10, LockMode::Shared),
            lock("c", 20, 30, LockMode::Exclusive),
        ];
        let req_range = OffsetRange::bounded(5, 15).unwrap();

        assert_eq!(ObjectLocks::find_conflict_in(&locks, &"a", req_range, LockMode::Shared), None);
    }

    #[test]
    fn find_conflict_in_returns_first_conflicting_lock_from_slice() {
        let first_conflict = lock("b", 10, 20, LockMode::Exclusive);
        let second_conflict = lock("c", 12, 18, LockMode::Exclusive);
        let locks =
            [lock("a", 0, 20, LockMode::Exclusive), first_conflict.clone(), second_conflict];
        let req_range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(
            ObjectLocks::find_conflict_in(&locks, &"a", req_range, LockMode::Shared),
            Some(&first_conflict)
        );
    }

    #[test]
    fn find_conflict_returns_none_when_locks_are_empty() {
        let locks = ObjectLocks::<&str>::default();
        let req_range = OffsetRange::bounded(0, 10).unwrap();

        assert_eq!(locks.find_conflict(&"alice", req_range, LockMode::Exclusive), None);
    }

    #[test]
    fn find_conflict_returns_none_when_only_same_owner_holds_overlapping_lock() {
        let locks = ObjectLocks::from(vec![lock("alice", 0, 20, LockMode::Exclusive)]);
        let req_range = OffsetRange::bounded(5, 15).unwrap();

        assert_eq!(locks.find_conflict(&"alice", req_range, LockMode::Exclusive), None);
    }

    #[test]
    fn find_conflict_returns_none_when_other_owner_holds_disjoint_lock() {
        let locks = ObjectLocks::from(vec![lock("alice", 0, 10, LockMode::Exclusive)]);
        let req_range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.find_conflict(&"bob", req_range, LockMode::Exclusive), None);
    }

    #[test]
    fn find_conflict_returns_none_when_other_owner_holds_shared_and_requested_is_shared() {
        let locks = ObjectLocks::from(vec![lock("alice", 0, 20, LockMode::Shared)]);
        let req_range = OffsetRange::bounded(10, 30).unwrap();

        assert_eq!(locks.find_conflict(&"bob", req_range, LockMode::Shared), None);
    }

    #[test]
    fn find_conflict_returns_lock_when_other_owner_holds_exclusive_and_requested_is_shared() {
        let existing = lock("alice", 0, 20, LockMode::Exclusive);
        let locks = ObjectLocks::from(vec![existing.clone()]);
        let req_range = OffsetRange::bounded(10, 30).unwrap();

        assert_eq!(locks.find_conflict(&"bob", req_range, LockMode::Shared), Some(&existing));
    }

    #[test]
    fn find_conflict_returns_lock_when_other_owner_holds_shared_and_requested_is_exclusive() {
        let existing = lock("alice", 0, 20, LockMode::Shared);
        let locks = ObjectLocks::from(vec![existing.clone()]);
        let req_range = OffsetRange::bounded(10, 30).unwrap();

        assert_eq!(locks.find_conflict(&"bob", req_range, LockMode::Exclusive), Some(&existing));
    }

    #[test]
    fn find_conflict_skips_compatible_locks_and_returns_conflicting_one() {
        let conflicting = lock("c", 15, 25, LockMode::Exclusive);
        let locks = ObjectLocks::from(vec![
            lock("b", 0, 10, LockMode::Exclusive),
            lock("a", 0, 10, LockMode::Exclusive),
            lock("d", 10, 20, LockMode::Shared),
            conflicting.clone(),
        ]);
        let req_range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.find_conflict(&"b", req_range, LockMode::Shared), Some(&conflicting));
    }

    #[test]
    fn remove_range_is_noop_when_locks_are_empty() {
        let mut locks = ObjectLocks::<&str>::default();
        locks.remove_range(&"alice", OffsetRange::bounded(0, 10).unwrap());

        assert!(locks.into_vec().is_empty());
    }

    #[test]
    fn remove_range_preserves_locks_of_other_owners() {
        let bob_lock = lock("bob", 0, 20, LockMode::Exclusive);
        let mut locks = ObjectLocks::from(vec![bob_lock.clone()]);

        locks.remove_range(&"alice", OffsetRange::bounded(0, 20).unwrap());

        assert_eq!(locks.into_vec(), vec![bob_lock]);
    }

    #[test]
    fn remove_range_preserves_disjoint_lock_of_same_owner() {
        let existing = lock("alice", 0, 10, LockMode::Exclusive);
        let mut locks = ObjectLocks::from(vec![existing.clone()]);

        locks.remove_range(&"alice", OffsetRange::bounded(10, 20).unwrap());

        assert_eq!(locks.into_vec(), vec![existing]);
    }

    #[test]
    fn remove_range_removes_lock_when_fully_covered() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 10, 20, LockMode::Exclusive)]);

        locks.remove_range(&"alice", OffsetRange::bounded(5, 25).unwrap());

        assert!(locks.into_vec().is_empty());
    }

    #[test]
    fn remove_range_trims_left_edge_of_matching_lock() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 10, 30, LockMode::Shared)]);

        locks.remove_range(&"alice", OffsetRange::bounded(5, 15).unwrap());

        assert_eq!(locks.into_vec(), vec![lock("alice", 15, 30, LockMode::Shared)]);
    }

    #[test]
    fn remove_range_trims_right_edge_of_matching_lock() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 10, 30, LockMode::Shared)]);

        locks.remove_range(&"alice", OffsetRange::bounded(25, 40).unwrap());

        assert_eq!(locks.into_vec(), vec![lock("alice", 10, 25, LockMode::Shared)]);
    }

    #[test]
    fn remove_range_splits_lock_into_two_when_middle_is_removed() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 10, 30, LockMode::Exclusive)]);

        locks.remove_range(&"alice", OffsetRange::bounded(15, 25).unwrap());

        assert_eq!(
            locks.into_vec(),
            vec![
                lock("alice", 10, 15, LockMode::Exclusive),
                lock("alice", 25, 30, LockMode::Exclusive),
            ]
        );
    }

    #[test]
    fn remove_range_updates_multiple_locks_of_same_owner_and_keeps_other_owners() {
        let bob_lock = lock("bob", 10, 20, LockMode::Shared);
        let mut locks = ObjectLocks::from(vec![
            lock("alice", 0, 10, LockMode::Shared),
            bob_lock.clone(),
            lock("alice", 20, 30, LockMode::Shared),
        ]);

        locks.remove_range(&"alice", OffsetRange::bounded(5, 25).unwrap());

        assert_eq!(
            locks.into_vec(),
            vec![
                lock("alice", 0, 5, LockMode::Shared),
                bob_lock,
                lock("alice", 25, 30, LockMode::Shared),
            ]
        );
    }

    #[test]
    fn remove_range_splits_unbounded_lock_when_bounded_middle_is_removed() {
        let mut locks = ObjectLocks::from(vec![unbounded_lock("alice", 10, LockMode::Exclusive)]);

        locks.remove_range(&"alice", OffsetRange::bounded(20, 30).unwrap());

        assert_eq!(
            locks.into_vec(),
            vec![
                lock("alice", 10, 20, LockMode::Exclusive),
                unbounded_lock("alice", 30, LockMode::Exclusive),
            ]
        );
    }

    #[test]
    fn try_insert_adds_lock_when_collection_is_empty() {
        let mut locks = ObjectLocks::<&str>::default();
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 10, 20, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_returns_conflict_and_leaves_locks_unchanged_when_other_owner_conflicts() {
        let alice_lock = lock("alice", 0, 20, LockMode::Shared);
        let bob_lock = lock("bob", 0, 20, LockMode::Shared);
        let mut locks = ObjectLocks::from(vec![alice_lock.clone(), bob_lock.clone()]);
        let range = OffsetRange::bounded(5, 15).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Err(bob_lock.clone()));
        assert_eq!(locks.into_vec(), vec![alice_lock, bob_lock]);
    }

    #[test]
    fn try_insert_allows_overlapping_shared_locks_for_different_owners() {
        let alice_lock = lock("alice", 0, 20, LockMode::Shared);
        let mut locks = ObjectLocks::from(vec![alice_lock.clone()]);
        let range = OffsetRange::bounded(10, 30).unwrap();

        assert_eq!(locks.try_insert(&"bob", range, LockMode::Shared), Ok(()));
        assert_eq!(locks.into_vec(), vec![alice_lock, lock("bob", 10, 30, LockMode::Shared)]);
    }

    #[test]
    fn try_insert_does_not_merge_adjacent_locks_of_different_owners() {
        let alice_lock = lock("alice", 0, 10, LockMode::Exclusive);
        let mut locks = ObjectLocks::from(vec![alice_lock.clone()]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"bob", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![alice_lock, lock("bob", 10, 20, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_merges_adjacent_locks_of_same_owner_and_mode() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 10, LockMode::Shared)]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Shared), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 20, LockMode::Shared)]);
    }

    #[test]
    fn try_insert_merges_overlapping_locks_of_same_owner_and_mode() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 15, LockMode::Exclusive)]);
        let range = OffsetRange::bounded(10, 25).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 25, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_bridges_two_disjoint_locks_of_same_owner_and_mode() {
        let mut locks = ObjectLocks::from(vec![
            lock("alice", 0, 10, LockMode::Exclusive),
            lock("alice", 20, 30, LockMode::Exclusive),
        ]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_is_idempotent_when_inserting_covered_subrange_with_same_mode() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 30, LockMode::Exclusive)]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_splits_and_upgrades_middle_of_shared_lock_to_exclusive() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 30, LockMode::Shared)]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(
            locks.into_vec(),
            vec![
                lock("alice", 0, 10, LockMode::Shared),
                lock("alice", 20, 30, LockMode::Shared),
                lock("alice", 10, 20, LockMode::Exclusive),
            ]
        );
    }

    #[test]
    fn try_insert_splits_and_downgrades_middle_of_exclusive_lock_to_shared() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 30, LockMode::Exclusive)]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Shared), Ok(()));
        assert_eq!(
            locks.into_vec(),
            vec![
                lock("alice", 0, 10, LockMode::Exclusive),
                lock("alice", 20, 30, LockMode::Exclusive),
                lock("alice", 10, 20, LockMode::Shared),
            ]
        );
    }

    #[test]
    fn try_insert_replaces_entire_lock_mode_when_new_range_covers_it() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 10, 20, LockMode::Shared)]);
        let range = OffsetRange::bounded(0, 30).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn try_insert_downgrades_middle_and_merges_with_adjacent_shared_locks() {
        let mut locks = ObjectLocks::from(vec![
            lock("alice", 0, 10, LockMode::Shared),
            lock("alice", 10, 20, LockMode::Exclusive),
            lock("alice", 20, 30, LockMode::Shared),
        ]);
        let range = OffsetRange::bounded(10, 20).unwrap();

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Shared), Ok(()));
        assert_eq!(locks.into_vec(), vec![lock("alice", 0, 30, LockMode::Shared)]);
    }

    #[test]
    fn try_insert_merges_bounded_lock_with_adjacent_unbounded_lock() {
        let mut locks = ObjectLocks::from(vec![lock("alice", 0, 10, LockMode::Exclusive)]);
        let range = OffsetRange::from_start(10);

        assert_eq!(locks.try_insert(&"alice", range, LockMode::Exclusive), Ok(()));
        assert_eq!(locks.into_vec(), vec![unbounded_lock("alice", 0, LockMode::Exclusive)]);
    }
}
