use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::ops::{Deref, DerefMut};

use crate::lock_manager::store::active_lock::ActiveLock;
use crate::lock_manager::store::LockStore;

/// In-memory lock store indexed by both object and owner for fast per-file and
/// per-owner (`release_owner`) lookups.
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

impl<Object, Owner> ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    /// Returns a mutable guard for one object's locks.
    /// On drop it syncs secondary indexes and puts the lock list back into the store.
    pub fn locks_mut(&mut self, object: &Object) -> ObjectLocksMut<'_, Object, Owner> {
        let (object, locks) =
            self.by_file.remove_entry(object).unwrap_or_else(|| (object.clone(), Vec::new()));

        let mut previous_owners = HashSet::with_capacity(locks.len());
        for lock in &locks {
            if !previous_owners.contains(&lock.owner) {
                previous_owners.insert(lock.owner.clone());
            }
        }

        ObjectLocksMut {
            object: Some(object),
            previous_owners,
            locks,
            by_file: &mut self.by_file,
            files_by_owner: &mut self.files_by_owner,
        }
    }
}

impl<Object, Owner> LockStore for ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    type Object = Object;
    type Owner = Owner;

    fn locks_for_object(&self, object: &Self::Object) -> &[ActiveLock<Self::Owner>] {
        self.by_file.get(object).map_or(&[], Vec::as_slice)
    }

    fn replace_object_locks(&mut self, object: &Self::Object, locks: Vec<ActiveLock<Self::Owner>>) {
        let previous = self.by_file.get(object).map(Vec::as_slice).unwrap_or(&[]);
        sync_owner_index(&mut self.files_by_owner, object, previous, &locks);

        if locks.is_empty() {
            self.by_file.remove(object);
        } else if let Some(existing) = self.by_file.get_mut(object) {
            *existing = locks;
        } else {
            self.by_file.insert(object.clone(), locks);
        }
    }

    fn modify_object_locks<R>(
        &mut self,
        object: &Self::Object,
        modify: impl FnOnce(&mut Vec<ActiveLock<Self::Owner>>) -> R,
    ) -> R {
        let mut guard = self.locks_mut(object);
        modify(&mut guard)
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

/// Guard over a mutable lock list for one object.
/// `DerefMut` gives in-place access; `Drop` restores store invariants.
pub struct ObjectLocksMut<'a, Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    object: Option<Object>,
    previous_owners: HashSet<Owner>,
    locks: Vec<ActiveLock<Owner>>,
    by_file: &'a mut HashMap<Object, Vec<ActiveLock<Owner>>>,
    files_by_owner: &'a mut HashMap<Owner, HashSet<Object>>,
}

impl<Object, Owner> Deref for ObjectLocksMut<'_, Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    type Target = Vec<ActiveLock<Owner>>;
    fn deref(&self) -> &Self::Target {
        &self.locks
    }
}

impl<Object, Owner> DerefMut for ObjectLocksMut<'_, Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.locks
    }
}

impl<Object, Owner> Drop for ObjectLocksMut<'_, Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    fn drop(&mut self) {
        let old_owners = std::mem::take(&mut self.previous_owners);
        let mut new_owners = HashSet::with_capacity(self.locks.len());
        for lock in &self.locks {
            if !new_owners.contains(&lock.owner) {
                new_owners.insert(lock.owner.clone());
            }
        }
        let Some(object) = self.object.as_ref() else {
            return;
        };

        for owner in old_owners.difference(&new_owners) {
            remove_object_from_owner(self.files_by_owner, owner, object);
        }
        for owner in new_owners.difference(&old_owners) {
            self.files_by_owner.entry(owner.clone()).or_default().insert(object.clone());
        }

        let locks = std::mem::take(&mut self.locks);
        let object = self.object.take().expect("object is present");
        if !locks.is_empty() {
            self.by_file.insert(object, locks);
        }
    }
}
fn remove_object_from_owner<Object, Owner>(
    files_by_owner: &mut HashMap<Owner, HashSet<Object>>,
    owner: &Owner,
    object: &Object,
) where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    if let Some(objects) = files_by_owner.get_mut(owner) {
        objects.remove(object);
        if objects.is_empty() {
            files_by_owner.remove(owner);
        }
    }
}

fn sync_owner_index<Object, Owner>(
    files_by_owner: &mut HashMap<Owner, HashSet<Object>>,
    object: &Object,
    previous_locks: &[ActiveLock<Owner>],
    next_locks: &[ActiveLock<Owner>],
) where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    let old_owners: HashSet<&Owner> = previous_locks.iter().map(|l| &l.owner).collect();
    let new_owners: HashSet<&Owner> = next_locks.iter().map(|l| &l.owner).collect();

    for &owner in old_owners.difference(&new_owners) {
        remove_object_from_owner(files_by_owner, owner, object);
    }

    for &owner in new_owners.difference(&old_owners) {
        files_by_owner.entry(owner.clone()).or_default().insert(object.clone());
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
    use crate::lock_manager::store::{ActiveLock, LockStore};
    use crate::lock_manager::{LockMode, OffsetRange};

    #[test]
    fn locks_for_object_returns_empty_when_object_has_no_locks() {
        let store = ByFileAndOwnerStore::<u64, &str>::default();

        let locks = store.locks_for_object(&42);
        assert!(locks.is_empty());
    }

    #[test]
    fn locks_for_object_returns_all_locks_for_target_object_only() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::default();
        let lock_a = ActiveLock {
            owner: "owner-1",
            range: OffsetRange::from_offset_len(0, 10).unwrap(),
            mode: LockMode::Exclusive,
        };
        let lock_b = ActiveLock {
            owner: "owner-2",
            range: OffsetRange::from_offset_len(20, 10).unwrap(),
            mode: LockMode::Shared,
        };

        store.replace_object_locks(&1, vec![lock_a.clone()]);
        store.replace_object_locks(&2, vec![lock_b]);

        let locks_on_1 = store.locks_for_object(&1);
        assert_eq!(locks_on_1, vec![lock_a]);
    }

    fn range(start: u64, len: u64) -> OffsetRange {
        OffsetRange::from_offset_len(start, len).unwrap()
    }

    fn lock(owner: &str, start: u64, len: u64, mode: LockMode) -> ActiveLock<&str> {
        ActiveLock { owner, range: range(start, len), mode }
    }

    #[test]
    fn replaces_locks_and_cleans_obsolete_owner_index() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(
            &10,
            vec![lock("a", 0, 100, LockMode::Exclusive), lock("b", 200, 50, LockMode::Shared)],
        );

        store.replace_object_locks(
            &10,
            vec![lock("b", 200, 50, LockMode::Shared), lock("c", 300, 20, LockMode::Exclusive)],
        );

        let locks = store.locks_for_object(&10);
        assert_eq!(locks.len(), 2);
        assert_eq!(locks[0].owner, "b");
        assert_eq!(locks[1].owner, "c");

        assert!(!store.files_by_owner.contains_key(&"a"));
        assert_eq!(store.files_by_owner.get(&"b"), Some(&HashSet::from([10])));
        assert_eq!(store.files_by_owner.get(&"c"), Some(&HashSet::from([10])));
    }

    #[test]
    fn replacing_with_empty_locks_removes_object_and_index_entries() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(&10, vec![lock("alice", 0, 64, LockMode::Exclusive)]);
        store.replace_object_locks(&20, vec![lock("alice", 0, 64, LockMode::Shared)]);

        store.replace_object_locks(&10, Vec::new());

        assert!(store.locks_for_object(&10).is_empty());
        assert_eq!(store.locks_for_object(&20).len(), 1);
    }

    #[test]
    fn multiple_locks_for_same_owner_on_one_object_keep_index_consistent() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(
            &10,
            vec![lock("alice", 0, 10, LockMode::Shared), lock("alice", 20, 10, LockMode::Shared)],
        );
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10])));

        store.replace_object_locks(&10, vec![lock("alice", 20, 10, LockMode::Shared)]);
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10])));

        store.replace_object_locks(&10, Vec::new());
        assert!(store.locks_for_object(&10).is_empty());
        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn remove_owner_is_noop_for_unknown_or_already_removed_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(&1, vec![lock("alice", 0, 16, LockMode::Exclusive)]);

        store.remove_owner(&"bob");
        assert_eq!(store.locks_for_object(&1).len(), 1);
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([1])));

        store.remove_owner(&"alice");
        assert!(store.locks_for_object(&1).is_empty());
        assert!(!store.files_by_owner.contains_key(&"alice"));

        store.remove_owner(&"alice");
        assert!(store.locks_for_object(&1).is_empty());
        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn remove_owner_clears_all_ranges_across_multiple_files_and_keeps_others() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(
            &10,
            vec![
                lock("alice", 0, 10, LockMode::Shared),
                lock("alice", 20, 10, LockMode::Shared),
                lock("bob", 50, 10, LockMode::Exclusive),
            ],
        );

        store.replace_object_locks(&20, vec![lock("alice", 0, 64, LockMode::Exclusive)]);

        store.remove_owner(&"alice");

        assert!(store.locks_for_object(&20).is_empty());

        let locks_10 = store.locks_for_object(&10);
        assert_eq!(locks_10, vec![lock("bob", 50, 10, LockMode::Exclusive)]);
    }

    #[test]
    fn locks_mut_syncs_owner_index_for_in_place_mutations() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.replace_object_locks(
            &10,
            vec![
                lock("alice", 0, 10, LockMode::Exclusive),
                lock("alice", 20, 10, LockMode::Shared),
            ],
        );

        {
            let mut locks = store.locks_mut(&10);
            locks.clear();
            locks.push(lock("bob", 0, 5, LockMode::Shared));
            locks.push(lock("bob", 10, 5, LockMode::Shared));
            locks.push(lock("carol", 20, 5, LockMode::Exclusive));
        }

        assert_eq!(store.locks_for_object(&10).len(), 3);
        assert!(!store.files_by_owner.contains_key(&"alice"));
        assert_eq!(store.files_by_owner.get(&"bob"), Some(&HashSet::from([10])));
        assert_eq!(store.files_by_owner.get(&"carol"), Some(&HashSet::from([10])));
    }

    #[test]
    fn locks_mut_removes_object_and_owner_entries_when_emptied() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.replace_object_locks(&10, vec![lock("alice", 0, 10, LockMode::Exclusive)]);

        store.locks_mut(&10).clear();

        assert!(store.locks_for_object(&10).is_empty());
        assert!(!store.by_file.contains_key(&10));
        assert!(!store.files_by_owner.contains_key(&"alice"));
    }

    #[test]
    fn modify_object_locks_mutates_in_place_and_returns_closure_result() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();
        store.replace_object_locks(&10, vec![lock("alice", 0, 10, LockMode::Shared)]);

        let len = store.modify_object_locks(&10, |locks| {
            locks.push(lock("bob", 20, 10, LockMode::Exclusive));
            locks.len()
        });

        assert_eq!(len, 2);
        assert_eq!(store.locks_for_object(&10).len(), 2);
        assert_eq!(store.files_by_owner.get(&"alice"), Some(&HashSet::from([10])));
        assert_eq!(store.files_by_owner.get(&"bob"), Some(&HashSet::from([10])));
    }
}
