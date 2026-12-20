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

#[cfg(test)]
impl<Object, Owner> ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + std::hash::Hash,
{
    /// Test-only view of the locks stored for `object`.
    pub(crate) fn locks_for_object(&self, object: &Object) -> &[ActiveLock<Owner>] {
        self.by_file.get(object).map(Vec::as_slice).unwrap_or_default()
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

    use super::{apply_acquire, remove_owner_range, ByFileAndOwnerStore};
    use crate::lock_manager::store::active_lock::ActiveLock;
    use crate::lock_manager::store::LockStore;
    use crate::lock_manager::{AcquireOutcome, LockConflict, LockMode, OffsetRange};

    fn bounded(start: u64, end: u64) -> OffsetRange {
        OffsetRange::bounded(start, end).unwrap()
    }

    fn lock(owner: &'static str, start: u64, end: u64, mode: LockMode) -> ActiveLock<&'static str> {
        ActiveLock { owner, range: bounded(start, end), mode }
    }

    #[test]
    fn apply_acquire_inserts_candidate_into_empty_locks() {
        let mut locks = vec![];

        apply_acquire(&mut locks, &"alice", bounded(10, 20), LockMode::Exclusive);

        assert_eq!(locks, vec![lock("alice", 10, 20, LockMode::Exclusive)]);
    }

    #[test]
    fn apply_acquire_merges_adjacent_lock_of_same_mode() {
        let mut locks = vec![lock("alice", 0, 10, LockMode::Shared)];

        apply_acquire(&mut locks, &"alice", bounded(10, 20), LockMode::Shared);

        assert_eq!(locks, vec![lock("alice", 0, 20, LockMode::Shared)]);
    }

    #[test]
    fn apply_acquire_bridges_two_disjoint_locks() {
        let mut locks =
            vec![lock("alice", 0, 10, LockMode::Shared), lock("alice", 20, 30, LockMode::Shared)];

        apply_acquire(&mut locks, &"alice", bounded(10, 20), LockMode::Shared);

        assert_eq!(locks, vec![lock("alice", 0, 30, LockMode::Shared)]);
    }

    #[test]
    fn apply_acquire_compacts_surviving_locks_after_merge() {
        let mut locks =
            vec![lock("alice", 0, 10, LockMode::Shared), lock("bob", 20, 30, LockMode::Exclusive)];

        apply_acquire(&mut locks, &"alice", bounded(10, 20), LockMode::Shared);

        assert_eq!(locks.len(), 2);
        assert!(locks.contains(&lock("alice", 0, 20, LockMode::Shared)));
        assert!(locks.contains(&lock("bob", 20, 30, LockMode::Exclusive)));
    }

    #[test]
    fn apply_acquire_replaces_overlapping_lock_with_new_mode() {
        let mut locks = vec![lock("alice", 0, 20, LockMode::Shared)];

        apply_acquire(&mut locks, &"alice", bounded(5, 15), LockMode::Exclusive);

        assert_eq!(locks.len(), 3);
        assert!(locks.contains(&lock("alice", 0, 5, LockMode::Shared)));
        assert!(locks.contains(&lock("alice", 15, 20, LockMode::Shared)));
        assert!(locks.contains(&lock("alice", 5, 15, LockMode::Exclusive)));
    }

    #[test]
    fn remove_owner_range_removes_all_fully_covered_locks() {
        let mut locks = vec![
            lock("alice", 0, 10, LockMode::Exclusive),
            lock("alice", 20, 30, LockMode::Exclusive),
        ];

        remove_owner_range(&mut locks, &"alice", bounded(0, 30));

        assert!(locks.is_empty());
    }

    #[test]
    fn remove_owner_range_trims_left_part() {
        let mut locks = vec![lock("alice", 10, 30, LockMode::Exclusive)];

        remove_owner_range(&mut locks, &"alice", bounded(5, 15));

        assert_eq!(locks, vec![lock("alice", 15, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn remove_owner_range_trims_right_part() {
        let mut locks = vec![lock("alice", 10, 30, LockMode::Exclusive)];

        remove_owner_range(&mut locks, &"alice", bounded(25, 35));

        assert_eq!(locks, vec![lock("alice", 10, 25, LockMode::Exclusive)]);
    }

    #[test]
    fn remove_owner_range_splits_lock() {
        let mut locks = vec![lock("alice", 10, 30, LockMode::Exclusive)];

        remove_owner_range(&mut locks, &"alice", bounded(15, 25));

        assert_eq!(
            locks,
            vec![
                lock("alice", 10, 15, LockMode::Exclusive),
                lock("alice", 25, 30, LockMode::Exclusive)
            ]
        );
    }

    #[test]
    fn remove_owner_range_ignores_other_owners() {
        let mut locks = vec![lock("bob", 10, 30, LockMode::Exclusive)];

        remove_owner_range(&mut locks, &"alice", bounded(15, 25));

        assert_eq!(locks, vec![lock("bob", 10, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn remove_owner_range_ignores_disjoint_lock_of_same_owner() {
        let mut locks = vec![lock("alice", 10, 30, LockMode::Exclusive)];

        remove_owner_range(&mut locks, &"alice", bounded(40, 50));

        assert_eq!(locks, vec![lock("alice", 10, 30, LockMode::Exclusive)]);
    }

    #[test]
    fn acquire_indexes_same_owner_for_multiple_objects() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10])));

        store.acquire(&20, &"alice", bounded(0, 10), LockMode::Exclusive);
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10, 20])));
    }

    #[test]
    fn denied_acquire_creates_no_entries_for_new_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);

        let outcome = store.acquire(&10, &"bob", bounded(5, 15), LockMode::Shared);

        assert_eq!(
            outcome,
            AcquireOutcome::Denied(LockConflict {
                owner: "alice",
                range: bounded(0, 10),
                mode: LockMode::Exclusive,
            })
        );
        assert_eq!(store.by_file[&10], vec![lock("alice", 0, 10, LockMode::Exclusive)]);
        assert!(!store.files_by_owner.contains_key(&"bob"));
    }

    #[test]
    fn unlock_clears_object_and_owner_index_when_last_lock_is_gone() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);

        store.unlock(&10, &"alice", bounded(0, 10));

        assert!(!store.by_file.contains_key(&10));
        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn unlock_keeps_owner_index_when_owner_still_holds_locks() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);
        store.acquire(&10, &"alice", bounded(20, 30), LockMode::Exclusive);

        store.unlock(&10, &"alice", bounded(0, 10));

        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10])));
    }

    #[test]
    fn unlock_removes_object_from_owner_index_but_keeps_owner_entry() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);
        store.acquire(&20, &"alice", bounded(0, 10), LockMode::Exclusive);

        store.unlock(&10, &"alice", bounded(0, 10));

        assert!(!store.by_file.contains_key(&10));
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([20])));
    }

    #[test]
    fn unlock_removes_owner_index_but_keeps_object_when_other_owner_holds_locks() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Exclusive);
        store.acquire(&10, &"bob", bounded(20, 30), LockMode::Exclusive);

        store.unlock(&10, &"alice", bounded(0, 10));

        assert!(!store.files_by_owner.contains_key(&"alice"));
        assert!(store.by_file.contains_key(&10));
    }

    #[test]
    fn remove_owner_removes_object_when_owner_was_last_holder() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Shared);

        store.remove_owner(&"alice");

        assert!(!store.by_file.contains_key(&10));
    }

    #[test]
    fn remove_owner_removes_only_target_owner_locks_and_index() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.acquire(&10, &"alice", bounded(0, 10), LockMode::Shared);
        store.acquire(&10, &"bob", bounded(20, 30), LockMode::Exclusive);

        store.remove_owner(&"alice");

        let locks = &store.by_file[&10];
        assert!(locks.iter().all(|lock| lock.owner != "alice"));
        assert!(locks.iter().any(|lock| lock.owner == "bob"));
        assert!(!store.files_by_owner.contains_key(&"alice"));
        assert_eq!(store.files_by_owner.get(&"bob"), Some(&HashSet::from([10])));
    }
}
