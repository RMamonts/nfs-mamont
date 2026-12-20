use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{LockConflict, LockMode, OffsetRange};

fn store_with_alice_exclusive(object: u64) -> ByFileAndOwnerStore<u64, &'static str> {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&object, &"alice", OffsetRange::bounded(0, 20).unwrap(), LockMode::Exclusive);
    store
}

#[test]
fn find_conflict_returns_none_for_empty_store() {
    let store = ByFileAndOwnerStore::<u64, &str>::new();

    assert_eq!(
        store.find_conflict(
            &42,
            &"alice",
            OffsetRange::bounded(0, 10).unwrap(),
            LockMode::Exclusive
        ),
        None
    );
}

#[test]
fn find_conflict_returns_conflict_for_target_object() {
    let store = store_with_alice_exclusive(1);

    assert_eq!(
        store.find_conflict(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Shared),
        Some(LockConflict {
            owner: "alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
    );
}

#[test]
fn find_conflict_ignores_locks_of_other_objects() {
    let store = store_with_alice_exclusive(2);

    assert_eq!(
        store.find_conflict(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Shared),
        None
    );
}

#[test]
fn find_conflict_returns_first_of_several_conflicts() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);
    store.acquire(&1, &"carol", OffsetRange::bounded(10, 15).unwrap(), LockMode::Shared);

    assert_eq!(
        store.find_conflict(&1, &"bob", OffsetRange::bounded(12, 18).unwrap(), LockMode::Exclusive),
        Some(LockConflict {
            owner: "alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Shared,
        })
    );
}

#[test]
fn find_conflict_ignores_locks_of_requesting_owner() {
    let store = store_with_alice_exclusive(1);

    assert_eq!(
        store.find_conflict(
            &1,
            &"alice",
            OffsetRange::bounded(10, 30).unwrap(),
            LockMode::Exclusive
        ),
        None
    );
}

#[test]
fn find_conflict_returns_none_for_shared_locks_of_other_owners() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);

    assert_eq!(
        store.find_conflict(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Shared),
        None
    );
}

#[test]
fn find_conflict_returns_conflict_with_unbounded_lock() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::from_start(10), LockMode::Exclusive);

    assert_eq!(
        store.find_conflict(&1, &"bob", OffsetRange::bounded(20, 30).unwrap(), LockMode::Shared),
        Some(LockConflict {
            owner: "alice",
            range: OffsetRange::from_start(10),
            mode: LockMode::Exclusive,
        })
    );
}
