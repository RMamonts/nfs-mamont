use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{LockMode, OffsetRange};

fn store_with_alice_exclusive(object: u64) -> ByFileAndOwnerStore<u64, &'static str> {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&object, &"alice", OffsetRange::bounded(0, 30).unwrap(), LockMode::Exclusive);
    store
}

#[test]
fn is_covered_returns_true_for_covering_lock() {
    let store = store_with_alice_exclusive(1);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_true_for_exact_range() {
    let store = store_with_alice_exclusive(1);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(0, 30).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_false_for_other_mode() {
    let store = store_with_alice_exclusive(1);

    assert!(!store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn is_covered_returns_false_for_other_owner() {
    let store = store_with_alice_exclusive(1);

    assert!(!store.is_covered(
        &1,
        &"bob",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_false_when_range_is_wider() {
    let store = store_with_alice_exclusive(1);

    assert!(!store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(0, 40).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_false_for_unknown_object() {
    let store = store_with_alice_exclusive(1);

    assert!(!store.is_covered(
        &2,
        &"alice",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_true_when_lock_is_unbounded() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::from_start(10), LockMode::Exclusive);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(20, 30).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn is_covered_returns_false_when_unbounded_lock_starts_later() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&1, &"alice", OffsetRange::from_start(20), LockMode::Exclusive);

    assert!(!store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(10, 15).unwrap(),
        LockMode::Exclusive
    ));
}
