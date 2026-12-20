use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{LockMode, OffsetRange};

fn store_with_alice_shared(
    object: u64,
    start: u64,
    end: u64,
) -> ByFileAndOwnerStore<u64, &'static str> {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&object, &"alice", OffsetRange::bounded(start, end).unwrap(), LockMode::Shared);
    store
}

#[test]
fn unlock_splits_owner_range() {
    let mut store = store_with_alice_shared(10, 10, 30);

    store.unlock(&10, &"alice", OffsetRange::bounded(15, 25).unwrap());

    assert!(store.is_covered(
        &10,
        &"alice",
        OffsetRange::bounded(10, 15).unwrap(),
        LockMode::Shared
    ));
    assert!(store.is_covered(
        &10,
        &"alice",
        OffsetRange::bounded(25, 30).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn unlock_removes_middle_of_owner_range() {
    let mut store = store_with_alice_shared(10, 10, 30);

    store.unlock(&10, &"alice", OffsetRange::bounded(15, 25).unwrap());

    assert!(!store.is_covered(
        &10,
        &"alice",
        OffsetRange::bounded(15, 25).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn unlock_leaves_other_owners_untouched() {
    let mut store = store_with_alice_shared(10, 10, 30);
    store.acquire(&10, &"bob", OffsetRange::bounded(40, 50).unwrap(), LockMode::Exclusive);

    store.unlock(&10, &"alice", OffsetRange::bounded(10, 30).unwrap());

    assert!(store.is_covered(
        &10,
        &"bob",
        OffsetRange::bounded(40, 50).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn unlock_removes_object_when_last_lock_is_gone() {
    let mut store = store_with_alice_shared(10, 10, 30);

    store.unlock(&10, &"alice", OffsetRange::bounded(10, 30).unwrap());

    assert_eq!(
        store.find_conflict(
            &10,
            &"bob",
            OffsetRange::bounded(10, 30).unwrap(),
            LockMode::Exclusive
        ),
        None
    );
}

#[test]
fn unlock_is_noop_for_unknown_object() {
    let mut store = store_with_alice_shared(1, 0, 10);

    store.unlock(&2, &"alice", OffsetRange::bounded(0, 10).unwrap());

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared));
}

#[test]
fn unlock_is_noop_for_unknown_owner() {
    let mut store = store_with_alice_shared(1, 0, 10);

    store.unlock(&1, &"bob", OffsetRange::bounded(0, 10).unwrap());

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared));
}

#[test]
fn unlock_is_noop_for_non_overlapping_range() {
    let mut store = store_with_alice_shared(1, 0, 10);

    store.unlock(&1, &"alice", OffsetRange::bounded(20, 30).unwrap());

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared));
}

#[test]
fn unlock_keeps_disjoint_lock_of_same_owner() {
    let mut store = store_with_alice_shared(1, 0, 10);
    store.acquire(&1, &"alice", OffsetRange::bounded(20, 30).unwrap(), LockMode::Shared);

    store.unlock(&1, &"alice", OffsetRange::bounded(0, 10).unwrap());

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(20, 30).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn unlock_splits_unbounded_lock() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::from_start(10), LockMode::Shared);

    store.unlock(&1, &"alice", OffsetRange::bounded(20, 30).unwrap());

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Shared
    ));
    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(30, 40).unwrap(),
        LockMode::Shared
    ));
}
