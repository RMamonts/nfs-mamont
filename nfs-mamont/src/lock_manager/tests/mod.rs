use crate::lock_manager::manager::LockManager;
use crate::lock_manager::store::active_lock::ActiveLock;
use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;

mod acquire;
mod release_owner;
mod test;
mod unlock;

fn manager_with_locks(
    entries: Vec<(u64, Vec<ActiveLock<&'static str>>)>,
) -> LockManager<ByFileAndOwnerStore<u64, &'static str>> {
    let mut store = ByFileAndOwnerStore::new();
    for (object, locks) in entries {
        for lock in locks {
            store.acquire(&object, &lock.owner, lock.range, lock.mode);
        }
    }
    LockManager::new(store)
}
