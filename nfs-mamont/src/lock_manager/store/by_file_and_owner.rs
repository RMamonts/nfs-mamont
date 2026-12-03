use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::lock_manager::store::active_lock::ActiveLock;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::types::LockResult;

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

impl<Object, Owner> LockStore for ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    type Object = Object;
    type Owner = Owner;

    fn locks_for_object(&self, object: &Self::Object) -> LockResult<Vec<ActiveLock<Self::Owner>>> {
        Ok(self.by_file.get(object).cloned().unwrap_or_default())
    }

    fn replace_object_locks(
        &mut self,
        object: &Self::Object,
        locks: Vec<ActiveLock<Self::Owner>>,
    ) -> LockResult<()> {
        if let Some(previous_locks) = self.by_file.remove(object) {
            for previous_lock in previous_locks {
                if let Some(objects) = self.files_by_owner.get_mut(&previous_lock.owner) {
                    objects.remove(object);
                    if objects.is_empty() {
                        self.files_by_owner.remove(&previous_lock.owner);
                    }
                }
            }
        }

        if !locks.is_empty() {
            for lock in &locks {
                self.files_by_owner.entry(lock.owner.clone()).or_default().insert(object.clone());
            }
            self.by_file.insert(object.clone(), locks);
        }

        Ok(())
    }

    fn remove_owner(&mut self, owner: &Self::Owner) -> LockResult<()> {
        let Some(files) = self.files_by_owner.remove(owner) else {
            return Ok(());
        };

        for file in files {
            if let Some(locks) = self.by_file.get_mut(&file) {
                locks.retain(|lock| &lock.owner != owner);
                if locks.is_empty() {
                    self.by_file.remove(&file);
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
    use crate::lock_manager::store::{ActiveLock, LockStore};
    use crate::lock_manager::{LockMode, OffsetRange};

    #[test]
    fn locks_for_object_returns_empty_when_object_has_no_locks() {
        let store = ByFileAndOwnerStore::<u64, &str>::default();

        let locks = store.locks_for_object(&42).unwrap();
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

        store.replace_object_locks(&1, vec![lock_a.clone()]).unwrap();
        store.replace_object_locks(&2, vec![lock_b]).unwrap();

        let locks_on_1 = store.locks_for_object(&1).unwrap();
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

        store
            .replace_object_locks(
                &10,
                vec![lock("a", 0, 100, LockMode::Exclusive), lock("b", 200, 50, LockMode::Shared)],
            )
            .unwrap();

        store
            .replace_object_locks(
                &10,
                vec![lock("b", 200, 50, LockMode::Shared), lock("c", 300, 20, LockMode::Exclusive)],
            )
            .unwrap();

        let locks = store.locks_for_object(&10).unwrap();
        assert_eq!(locks.len(), 2);
        assert_eq!(locks[0].owner, "b");
        assert_eq!(locks[1].owner, "c");

        store.remove_owner(&"a").unwrap();
        assert_eq!(store.locks_for_object(&10).unwrap().len(), 2);
    }

    #[test]
    fn replacing_with_empty_locks_removes_object_and_index_entries() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store.replace_object_locks(&10, vec![lock("alice", 0, 64, LockMode::Exclusive)]).unwrap();
        store.replace_object_locks(&20, vec![lock("alice", 0, 64, LockMode::Shared)]).unwrap();

        store.replace_object_locks(&10, Vec::new()).unwrap();

        assert!(store.locks_for_object(&10).unwrap().is_empty());
        assert_eq!(store.locks_for_object(&20).unwrap().len(), 1);
    }

    #[test]
    fn multiple_locks_for_same_owner_on_one_object_keep_index_consistent() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store
            .replace_object_locks(
                &10,
                vec![
                    lock("alice", 0, 10, LockMode::Shared),
                    lock("alice", 20, 10, LockMode::Shared),
                ],
            )
            .unwrap();

        store.replace_object_locks(&10, Vec::new()).unwrap();
        assert!(store.locks_for_object(&10).unwrap().is_empty());

        store.replace_object_locks(&10, Vec::new()).unwrap();
        assert!(store.locks_for_object(&10).unwrap().is_empty());
    }

    #[test]
    fn remove_owner_is_noop_for_unknown_or_already_removed_owner() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        assert!(store.remove_owner(&"missing").is_ok());

        store.replace_object_locks(&1, vec![lock("alice", 0, 16, LockMode::Exclusive)]).unwrap();

        store.remove_owner(&"alice").unwrap();
        assert!(store.remove_owner(&"alice").is_ok());
        assert!(store.locks_for_object(&1).unwrap().is_empty());
    }

    #[test]
    fn remove_owner_clears_all_ranges_across_multiple_files_and_keeps_others() {
        let mut store = ByFileAndOwnerStore::<u64, &str>::new();

        store
            .replace_object_locks(
                &10,
                vec![
                    lock("alice", 0, 10, LockMode::Shared),
                    lock("alice", 20, 10, LockMode::Shared),
                    lock("bob", 50, 10, LockMode::Exclusive),
                ],
            )
            .unwrap();

        store.replace_object_locks(&20, vec![lock("alice", 0, 64, LockMode::Exclusive)]).unwrap();

        store.remove_owner(&"alice").unwrap();

        assert!(store.locks_for_object(&20).unwrap().is_empty());

        let locks_10 = store.locks_for_object(&10).unwrap();
        assert_eq!(locks_10, vec![lock("bob", 50, 10, LockMode::Exclusive)]);
    }
}
