use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::lock_manager::store::active_lock::ActiveLock;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{AcquireOutcome, LockConflict, LockMode, OffsetRange};

/// In-memory lock store indexed by both object and owner for fast per-file and
/// per-owner (`remove_owner`) lookups.
#[derive(Debug)]
pub struct ByFileAndOwnerStore<Object, Owner> {
    by_file: HashMap<Object, Vec<ActiveLock<Owner>>>,
    files_by_owner: HashMap<Owner, HashSet<Object>>,
}

impl<Object, Owner> Default for ByFileAndOwnerStore<Object, Owner> {
    fn default() -> Self {
        Self { by_file: HashMap::new(), files_by_owner: HashMap::new() }
    }
}

impl<Object, Owner> ByFileAndOwnerStore<Object, Owner> {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<Object, Owner> LockStore for ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    type Object = Object;
    type Owner = Owner;

    fn find_conflict(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> Option<LockConflict<Self::Owner>> {
        self.by_file.get(object).and_then(|locks| {
            locks.iter().find(|lock| lock.conflicts_with(owner, range, mode)).map(|lock| {
                LockConflict { owner: lock.owner.clone(), range: lock.range, mode: lock.mode }
            })
        })
    }

    fn is_covered(
        &self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> bool {
        self.by_file.get(object).is_some_and(|locks| {
            locks.iter().any(|lock| {
                &lock.owner == owner && lock.mode == mode && lock.range.contains_range(&range)
            })
        })
    }

    fn acquire(
        &mut self,
        object: &Self::Object,
        owner: &Self::Owner,
        range: OffsetRange,
        mode: LockMode,
    ) -> AcquireOutcome<Self::Owner> {
        if let Some(conflict) = self.find_conflict(object, owner, range, mode) {
            return AcquireOutcome::Denied(conflict);
        }
        if self.is_covered(object, owner, range, mode) {
            return AcquireOutcome::Noop;
        }

        apply_acquire(self.by_file.entry(object.clone()).or_default(), owner, range, mode);
        add_object_to_owner(&mut self.files_by_owner, owner, object);
        AcquireOutcome::Granted
    }

    fn unlock(&mut self, object: &Self::Object, owner: &Self::Owner, range: OffsetRange) {
        let Some(locks) = self.by_file.get_mut(object) else {
            return;
        };
        if !locks.iter().any(|lock| &lock.owner == owner && lock.range.overlaps(&range)) {
            return;
        }

        remove_owner_range(locks, owner, range);

        let still_held = locks.iter().any(|lock| &lock.owner == owner);
        let now_empty = locks.is_empty();
        if now_empty {
            self.by_file.remove(object);
        }
        if !still_held {
            remove_object_from_owner(&mut self.files_by_owner, owner, object);
        }
    }

    fn remove_owner(&mut self, owner: &Self::Owner) {
        let Some(files) = self.files_by_owner.remove(owner) else {
            return;
        };

        for file in files {
            if let Some(locks) = self.by_file.get_mut(&file) {
                locks.retain(|lock| &lock.owner != owner);
                if locks.is_empty() {
                    self.by_file.remove(&file);
                }
            }
        }
    }
}

fn apply_acquire<Owner: PartialEq + Clone>(
    locks: &mut Vec<ActiveLock<Owner>>,
    owner: &Owner,
    range: OffsetRange,
    mode: LockMode,
) {
    remove_owner_range(locks, owner, range);

    let mut candidate = ActiveLock { owner: owner.clone(), range, mode };

    // Stable in-place compaction: entries absorbed into `candidate` are dropped,
    // survivors are shifted to the front in their original order.
    let mut next_kept = 0;

    for read in 0..locks.len() {
        if let Some(merged_lock) = candidate.try_merge(&locks[read]) {
            candidate = merged_lock; // consumed: this slot will be dropped
            continue;
        }

        if next_kept != read {
            // `next_kept` is a consumed slot; swap parks its garbage at `read`,
            // which is never visited again.
            locks.swap(next_kept, read);
        }
        next_kept += 1;
    }

    locks.truncate(next_kept);
    locks.push(candidate);
}

fn remove_owner_range<Owner: PartialEq + Clone>(
    locks: &mut Vec<ActiveLock<Owner>>,
    owner: &Owner,
    range: OffsetRange,
) {
    let mut index = 0;

    while index < locks.len() {
        let lock = &locks[index];
        if &lock.owner != owner || !lock.range.overlaps(&range) {
            index += 1;
            continue;
        }

        let (left, right) = lock.subtract_range(range);
        match (left, right) {
            (None, None) => {
                locks.remove(index);
            }
            (Some(left), None) => {
                locks[index] = left;
                index += 1;
            }
            (None, Some(right)) => {
                locks[index] = right;
                index += 1;
            }
            (Some(left), Some(right)) => {
                locks[index] = left;
                locks.push(right);
                index += 1;
            }
        }
    }
}

fn add_object_to_owner<Object, Owner>(
    files_by_owner: &mut HashMap<Owner, HashSet<Object>>,
    owner: &Owner,
    object: &Object,
) where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    if let Some(objects) = files_by_owner.get_mut(owner) {
        objects.insert(object.clone());
        return;
    }

    files_by_owner.insert(owner.clone(), HashSet::from([object.clone()]));
}

fn remove_object_from_owner<Object, Owner>(
    files_by_owner: &mut HashMap<Owner, HashSet<Object>>,
    owner: &Owner,
    object: &Object,
) where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash,
{
    if let Some(objects) = files_by_owner.get_mut(owner) {
        objects.remove(object);
        if objects.is_empty() {
            files_by_owner.remove(owner);
        }
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::lock_manager::store::active_lock::ActiveLock;
    use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
    use crate::lock_manager::store::LockStore;
    use crate::lock_manager::{AcquireOutcome, LockConflict, LockMode, OffsetRange};

    fn range(start: u64, len: u64) -> OffsetRange {
        OffsetRange::from_offset_len(start, len).unwrap()
    }

    fn lock(owner: &'static str, start: u64, len: u64, mode: LockMode) -> ActiveLock<&'static str> {
        ActiveLock { owner, range: range(start, len), mode }
    }

    fn setup_locks(
        store: &mut ByFileAndOwnerStore<u64, &'static str>,
        object: u64,
        locks: Vec<ActiveLock<&'static str>>,
    ) {
        for lock in locks {
            assert_eq!(
                store.acquire(&object, &lock.owner, lock.range, lock.mode),
                AcquireOutcome::Granted
            );
        }
    }

    fn stored(
        store: &ByFileAndOwnerStore<u64, &'static str>,
        object: &u64,
    ) -> Vec<ActiveLock<&'static str>> {
        store.by_file.get(object).cloned().unwrap_or_default()
    }

    #[test]
    fn find_conflict_returns_none_for_empty_store() {
        let store = ByFileAndOwnerStore::<u64, &str>::new();

        assert_eq!(store.find_conflict(&42, &"alice", range(0, 10), LockMode::Exclusive), None);
    }

    #[test]
    fn find_conflict_returns_conflict_for_target_object() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        let alice_lock = lock("alice", 0, 20, LockMode::Exclusive);
        setup_locks(&mut store, 1, vec![alice_lock.clone()]);

        assert_eq!(
            store.find_conflict(&1, &"bob", range(10, 20), LockMode::Shared),
            Some(LockConflict {
                owner: "alice",
                range: alice_lock.range,
                mode: LockMode::Exclusive,
            })
        );
    }

    #[test]
    fn find_conflict_ignores_locks_of_other_objects() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 2, vec![lock("alice", 0, 20, LockMode::Exclusive)]);

        assert_eq!(store.find_conflict(&1, &"bob", range(10, 20), LockMode::Shared), None);
    }

    #[test]
    fn find_conflict_returns_first_of_several_conflicts() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        let first = lock("alice", 0, 20, LockMode::Shared);
        setup_locks(&mut store, 1, vec![first.clone(), lock("carol", 10, 5, LockMode::Shared)]);

        assert_eq!(
            store.find_conflict(&1, &"bob", range(10, 20), LockMode::Exclusive),
            Some(LockConflict { owner: "alice", range: first.range, mode: LockMode::Shared })
        );
    }

    #[test]
    fn is_covered_returns_true_for_covering_lock() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 30, LockMode::Exclusive)]);

        assert!(store.is_covered(&1, &"alice", range(10, 10), LockMode::Exclusive));
    }

    #[test]
    fn is_covered_returns_false_for_other_mode() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 30, LockMode::Exclusive)]);

        assert!(!store.is_covered(&1, &"alice", range(10, 10), LockMode::Shared));
    }

    #[test]
    fn is_covered_returns_false_for_other_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 30, LockMode::Exclusive)]);

        assert!(!store.is_covered(&1, &"bob", range(10, 10), LockMode::Exclusive));
    }

    #[test]
    fn is_covered_returns_false_when_range_is_wider() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 30, LockMode::Exclusive)]);

        assert!(!store.is_covered(&1, &"alice", range(0, 40), LockMode::Exclusive));
    }

    #[test]
    fn acquire_grants_new_lock() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        assert_eq!(
            store.acquire(&1, &"alice", range(10, 10), LockMode::Exclusive),
            AcquireOutcome::Granted
        );
        assert_eq!(stored(&store, &1), vec![lock("alice", 10, 10, LockMode::Exclusive)]);
    }

    #[test]
    fn acquire_indexes_owner_of_new_lock() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.acquire(&1, &"alice", range(10, 10), LockMode::Exclusive);

        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([1])));
    }

    #[test]
    fn acquire_returns_noop_for_covered_subrange_without_mutating() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 30, LockMode::Exclusive)]);

        assert_eq!(
            store.acquire(&1, &"alice", range(10, 10), LockMode::Exclusive),
            AcquireOutcome::Noop
        );
        assert_eq!(stored(&store, &1), vec![lock("alice", 0, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn acquire_returns_denied_with_conflicting_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 20, LockMode::Exclusive)]);

        assert_eq!(
            store.acquire(&1, &"bob", range(10, 20), LockMode::Shared),
            AcquireOutcome::Denied(LockConflict {
                owner: "alice",
                range: range(0, 20),
                mode: LockMode::Exclusive,
            })
        );
        assert_eq!(stored(&store, &1).len(), 1);
        assert!(!store.files_by_owner.contains_key(&"bob"));
    }

    #[test]
    fn acquire_merges_adjacent_locks_of_same_mode() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 10, LockMode::Shared)]);

        store.acquire(&1, &"alice", range(10, 10), LockMode::Shared);

        assert_eq!(stored(&store, &1), vec![lock("alice", 0, 20, LockMode::Shared)]);
    }

    #[test]
    fn acquire_splits_existing_lock_on_mode_upgrade() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 20, LockMode::Shared)]);

        store.acquire(&1, &"alice", range(5, 10), LockMode::Exclusive);

        assert_eq!(
            stored(&store, &1),
            vec![
                lock("alice", 0, 5, LockMode::Shared),
                lock("alice", 15, 5, LockMode::Shared),
                lock("alice", 5, 10, LockMode::Exclusive),
            ]
        );
    }

    #[test]
    fn acquiring_locks_for_multiple_owners_keeps_owner_index() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(
            &mut store,
            10,
            vec![lock("a", 0, 10, LockMode::Exclusive), lock("b", 20, 10, LockMode::Shared)],
        );

        assert_eq!(store.files_by_owner.get(&"a"), Some(&HashSet::from([10])));
        assert_eq!(store.files_by_owner.get(&"b"), Some(&HashSet::from([10])));
    }

    #[test]
    fn unlock_splits_owner_range() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 10, vec![lock("alice", 10, 20, LockMode::Shared)]);

        store.unlock(&10, &"alice", range(15, 10));

        assert_eq!(
            stored(&store, &10),
            vec![lock("alice", 10, 5, LockMode::Shared), lock("alice", 25, 5, LockMode::Shared)]
        );
    }

    #[test]
    fn unlock_leaves_other_owners_untouched() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(
            &mut store,
            10,
            vec![lock("alice", 10, 20, LockMode::Shared), lock("bob", 40, 10, LockMode::Exclusive)],
        );

        store.unlock(&10, &"alice", range(10, 20));

        assert_eq!(stored(&store, &10), vec![lock("bob", 40, 10, LockMode::Exclusive)]);
        assert_eq!(store.files_by_owner.get(&"bob"), Some(&HashSet::from([10])));
    }

    #[test]
    fn unlock_removes_object_when_last_lock_is_gone() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 10, vec![lock("alice", 0, 10, LockMode::Exclusive)]);

        store.unlock(&10, &"alice", range(0, 10));

        assert!(!store.by_file.contains_key(&10));
    }

    #[test]
    fn unlock_removes_owner_index_when_last_lock_is_gone() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 10, vec![lock("alice", 0, 10, LockMode::Exclusive)]);

        store.unlock(&10, &"alice", range(0, 10));

        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn unlock_is_noop_for_unknown_object() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 10, LockMode::Exclusive)]);

        store.unlock(&2, &"alice", range(0, 10));

        assert_eq!(stored(&store, &1), vec![lock("alice", 0, 10, LockMode::Exclusive)]);
    }

    #[test]
    fn unlock_is_noop_for_unknown_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 10, LockMode::Exclusive)]);

        store.unlock(&1, &"bob", range(0, 10));

        assert_eq!(stored(&store, &1), vec![lock("alice", 0, 10, LockMode::Exclusive)]);
        assert!(!store.files_by_owner.contains_key(&"bob"));
    }

    #[test]
    fn remove_owner_removes_locks_from_all_objects() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 10, vec![lock("alice", 0, 10, LockMode::Shared)]);
        setup_locks(&mut store, 20, vec![lock("alice", 0, 64, LockMode::Exclusive)]);

        store.remove_owner(&"alice");

        assert!(stored(&store, &10).is_empty());
        assert!(stored(&store, &20).is_empty());
    }

    #[test]
    fn remove_owner_keeps_locks_of_other_owners() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(
            &mut store,
            10,
            vec![lock("alice", 0, 10, LockMode::Shared), lock("bob", 50, 10, LockMode::Exclusive)],
        );

        store.remove_owner(&"alice");

        assert_eq!(stored(&store, &10), vec![lock("bob", 50, 10, LockMode::Exclusive)]);
    }

    #[test]
    fn remove_owner_removes_owner_index() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 10, vec![lock("alice", 0, 10, LockMode::Shared)]);

        store.remove_owner(&"alice");

        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn remove_owner_keeps_owner_index_of_other_owners() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(
            &mut store,
            10,
            vec![lock("alice", 0, 10, LockMode::Shared), lock("bob", 50, 10, LockMode::Exclusive)],
        );

        store.remove_owner(&"alice");

        assert_eq!(store.files_by_owner.get(&"bob"), Some(&HashSet::from([10])));
    }

    #[test]
    fn remove_owner_is_noop_for_unknown_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 16, LockMode::Exclusive)]);

        store.remove_owner(&"bob");

        assert_eq!(stored(&store, &1), vec![lock("alice", 0, 16, LockMode::Exclusive)]);
    }

    #[test]
    fn remove_owner_is_noop_when_called_again() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        setup_locks(&mut store, 1, vec![lock("alice", 0, 16, LockMode::Exclusive)]);

        store.remove_owner(&"alice");
        store.remove_owner(&"alice");

        assert!(stored(&store, &1).is_empty());
        assert!(!store.files_by_owner.contains_key(&"alice"));
    }
}
