use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{LockMode, OffsetRange};

fn store_with_alice_and_bob() -> ByFileAndOwnerStore<u64, &'static str> {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&10, &"alice", OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared);
    store.acquire(&20, &"alice", OffsetRange::bounded(0, 20).unwrap(), LockMode::Exclusive);
    store.acquire(&10, &"bob", OffsetRange::bounded(50, 60).unwrap(), LockMode::Exclusive);
    store
}

#[test]
fn remove_owner_removes_only_target_owners_locks() {
    let mut store = store_with_alice_and_bob();

    store.remove_owner(&"alice");

    assert!(!store.is_covered(
        &10,
        &"alice",
        OffsetRange::bounded(0, 10).unwrap(),
        LockMode::Shared
    ));
    assert!(!store.is_covered(
        &20,
        &"alice",
        OffsetRange::bounded(0, 20).unwrap(),
        LockMode::Exclusive
    ));
    assert!(store.is_covered(
        &10,
        &"bob",
        OffsetRange::bounded(50, 60).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn remove_owner_is_noop_for_unknown_owner() {
    let mut store = store_with_alice_and_bob();

    store.remove_owner(&"carol");

    assert!(store.is_covered(
        &10,
        &"alice",
        OffsetRange::bounded(0, 10).unwrap(),
        LockMode::Shared
    ));
}
