use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::Barrier;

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
            range: OffsetRange::unbounded(),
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

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn acquire_grants_exactly_one_exclusive_lock_under_concurrent_contention() {
    const TASKS: usize = 16;

    let manager = Arc::new(LockManager::<ByFileAndOwnerStore<u64, usize>>::default());
    let barrier = Arc::new(Barrier::new(TASKS));
    let range = OffsetRange::bounded(0, 100).unwrap();

    let mut handles = Vec::with_capacity(TASKS);
    for owner_id in 0..TASKS {
        let manager = Arc::clone(&manager);
        let barrier = Arc::clone(&barrier);

        handles.push(tokio::spawn(async move {
            barrier.wait().await;
            let result = manager
                .acquire(AcquireLockRequest {
                    object: &1,
                    owner: &owner_id,
                    range,
                    mode: LockMode::Exclusive,
                })
                .await;
            (owner_id, result)
        }));
    }

    let mut winner = None;
    let mut conflicts = Vec::new();

    for handle in handles {
        let (owner_id, result) = handle.await.unwrap();
        match result {
            AcquireResult::Granted => {
                assert!(winner.is_none(), "more than one exclusive lock was granted");
                winner = Some(owner_id);
            }
            AcquireResult::Denied(conflict) => conflicts.push(conflict),
        }
    }

    let winner = winner.expect("one task must acquire the exclusive lock");
    assert_eq!(conflicts.len(), TASKS - 1);
    assert!(conflicts.iter().all(|c| c.owner == winner && c.range == range));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn acquire_grants_all_overlapping_shared_locks_concurrently() {
    const TASKS: usize = 16;

    let manager = Arc::new(LockManager::<ByFileAndOwnerStore<u64, usize>>::default());
    let barrier = Arc::new(Barrier::new(TASKS));
    let range = OffsetRange::bounded(0, 100).unwrap();

    let mut handles = Vec::with_capacity(TASKS);
    for owner_id in 0..TASKS {
        let manager = Arc::clone(&manager);
        let barrier = Arc::clone(&barrier);

        handles.push(tokio::spawn(async move {
            barrier.wait().await;
            manager
                .acquire(AcquireLockRequest {
                    object: &1,
                    owner: &owner_id,
                    range,
                    mode: LockMode::Shared,
                })
                .await
        }));
    }

    for handle in handles {
        assert_eq!(handle.await.unwrap(), AcquireResult::Granted);
    }
}
