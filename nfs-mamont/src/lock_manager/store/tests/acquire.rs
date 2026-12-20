use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::store::LockStore;
use crate::lock_manager::{AcquireOutcome, LockConflict, LockMode, OffsetRange};

fn store_with_alice(
    object: u64,
    range: OffsetRange,
    mode: LockMode,
) -> ByFileAndOwnerStore<u64, &'static str> {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();
    store.acquire(&object, &"alice", range, mode);
    store
}

#[test]
fn acquire_grants_new_lock() {
    let mut store = ByFileAndOwnerStore::<u64, &str>::new();

    assert_eq!(
        store.acquire(&1, &"alice", OffsetRange::bounded(10, 20).unwrap(), LockMode::Exclusive),
        AcquireOutcome::Granted
    );
    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(10, 20).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn acquire_returns_noop_for_covered_subrange() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 30).unwrap(), LockMode::Exclusive);

    assert_eq!(
        store.acquire(&1, &"alice", OffsetRange::bounded(10, 20).unwrap(), LockMode::Exclusive),
        AcquireOutcome::Noop
    );
}

#[test]
fn acquire_noop_leaves_existing_lock_unchanged() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 30).unwrap(), LockMode::Exclusive);

    store.acquire(&1, &"alice", OffsetRange::bounded(10, 20).unwrap(), LockMode::Exclusive);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(0, 30).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn acquire_denies_conflicting_owner() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Exclusive);

    assert_eq!(
        store.acquire(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Shared),
        AcquireOutcome::Denied(LockConflict {
            owner: "alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
    );
}

#[test]
fn acquire_denied_leaves_existing_lock_unchanged() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Exclusive);

    store.acquire(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Shared);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(0, 20).unwrap(),
        LockMode::Exclusive
    ));
}

#[test]
fn acquire_denies_exclusive_request_against_shared_lock_of_other_owner() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);

    assert_eq!(
        store.acquire(&1, &"bob", OffsetRange::bounded(10, 30).unwrap(), LockMode::Exclusive),
        AcquireOutcome::Denied(LockConflict {
            owner: "alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Shared,
        })
    );
}

#[test]
fn acquire_grants_shared_lock_to_other_owner_for_same_range() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);

    assert_eq!(
        store.acquire(&1, &"bob", OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared),
        AcquireOutcome::Granted
    );
}

#[test]
fn acquire_merges_adjacent_locks_of_same_mode() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared);

    store.acquire(&1, &"alice", OffsetRange::bounded(10, 20).unwrap(), LockMode::Shared);

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared));
}

#[test]
fn acquire_bridges_two_disjoint_locks_of_same_mode() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 10).unwrap(), LockMode::Shared);
    store.acquire(&1, &"alice", OffsetRange::bounded(20, 30).unwrap(), LockMode::Shared);

    store.acquire(&1, &"alice", OffsetRange::bounded(10, 20).unwrap(), LockMode::Shared);

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 30).unwrap(), LockMode::Shared));
}

#[test]
fn acquire_splits_existing_lock_on_mode_upgrade() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);

    store.acquire(&1, &"alice", OffsetRange::bounded(5, 15).unwrap(), LockMode::Exclusive);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(5, 15).unwrap(),
        LockMode::Exclusive
    ));
    assert!(!store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(0, 20).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn acquire_keeps_remainder_after_mode_upgrade() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 20).unwrap(), LockMode::Shared);

    store.acquire(&1, &"alice", OffsetRange::bounded(5, 15).unwrap(), LockMode::Exclusive);

    assert!(store.is_covered(&1, &"alice", OffsetRange::bounded(0, 5).unwrap(), LockMode::Shared));
    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(15, 20).unwrap(),
        LockMode::Shared
    ));
}

#[test]
fn acquire_extends_bounded_lock_to_unbounded() {
    let mut store = store_with_alice(1, OffsetRange::bounded(0, 30).unwrap(), LockMode::Shared);

    store.acquire(&1, &"alice", OffsetRange::from_start(30), LockMode::Shared);

    assert!(store.is_covered(
        &1,
        &"alice",
        OffsetRange::bounded(40, 50).unwrap(),
        LockMode::Shared
    ));
}
