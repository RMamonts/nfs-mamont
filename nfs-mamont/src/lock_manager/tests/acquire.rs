use std::sync::atomic::Ordering;

use crate::lock_manager::manager::LockManager;
use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::test_helpers::{lock, CountingStore};
use crate::lock_manager::tests::manager_with_locks;
use crate::lock_manager::{LockConflict, LockMode, OffsetRange};

#[tokio::test]
async fn acquire_skips_store_write_on_idempotent_subrange() {
    let (store, replace_calls) = CountingStore::new(ByFileAndOwnerStore::<u64, &str>::new());
    let manager = LockManager::new(store);

    manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 30).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    let res = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(10, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(res, AcquireResult::Granted);
    assert_eq!(replace_calls.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn acquire_skips_store_write_when_denied_by_conflict() {
    let (store, replace_calls) = CountingStore::new(ByFileAndOwnerStore::<u64, &str>::new());
    let manager = LockManager::new(store);

    manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    let res = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"bob",
            range: OffsetRange::bounded(10, 30).unwrap(),
            mode: LockMode::Shared,
        })
        .await;

    assert!(matches!(res, AcquireResult::Denied(_)));
    assert_eq!(replace_calls.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn acquire_writes_store_when_downgrading_already_covered_subrange() {
    let (store, replace_calls) = CountingStore::new(ByFileAndOwnerStore::<u64, &str>::new());
    let manager = LockManager::new(store);

    manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 30).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    let res = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(10, 20).unwrap(),
            mode: LockMode::Shared,
        })
        .await;

    assert_eq!(res, AcquireResult::Granted);
    assert_eq!(replace_calls.load(Ordering::Relaxed), 2);
}

#[tokio::test]
async fn acquire_returns_granted_when_store_is_empty() {
    let manager = LockManager::<ByFileAndOwnerStore<u64, &str>>::default();

    let res = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::from_start(0),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(res, AcquireResult::Granted);
}

#[tokio::test]
async fn acquire_persists_lock_in_store_when_granted() {
    let manager = LockManager::<ByFileAndOwnerStore<u64, &str>>::default();

    let _ = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(10, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(manager.stored_locks(&1).await, vec![lock("alice", 10, 20, LockMode::Exclusive)]);
}

#[tokio::test]
async fn acquire_returns_denied_when_other_owner_holds_conflicting_lock() {
    let manager = manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Exclusive)])]);

    let res = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"bob",
            range: OffsetRange::bounded(10, 30).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(
        res,
        AcquireResult::Denied(LockConflict {
            owner: "alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
    );
}

#[tokio::test]
async fn acquire_leaves_store_unchanged_when_denied() {
    let initial = vec![lock("alice", 0, 20, LockMode::Exclusive)];
    let manager = manager_with_locks(vec![(1, initial.clone())]);

    let _ = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"bob",
            range: OffsetRange::from_start(10),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(manager.stored_locks(&1).await, initial);
}

#[tokio::test]
async fn acquire_returns_granted_when_conflicting_lock_is_on_different_object() {
    let manager = manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Exclusive)])]);

    let res = manager
        .acquire(AcquireLockRequest {
            object: &2,
            owner: &"bob",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(res, AcquireResult::Granted);
}

#[tokio::test]
async fn acquire_persists_updated_locks_when_same_owner_upgrades_mode() {
    let manager = manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Shared)])]);

    let _ = manager
        .acquire(AcquireLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        })
        .await;

    assert_eq!(manager.stored_locks(&1).await, vec![lock("alice", 0, 20, LockMode::Exclusive)]);
}
