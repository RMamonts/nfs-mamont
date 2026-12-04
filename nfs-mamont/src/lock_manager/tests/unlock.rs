use crate::lock_manager::manager::LockManager;
use crate::lock_manager::ops::unlock::{UnlockLock, UnlockLockRequest};
use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::test_helpers::lock;
use crate::lock_manager::tests::manager_with_locks;
use crate::lock_manager::{LockMode, OffsetRange};

#[tokio::test]
async fn unlock_succeeds_and_keeps_store_empty_when_object_has_no_locks() {
    let manager = LockManager::<ByFileAndOwnerStore<u64, &str>>::default();

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 10).unwrap(),
        })
        .await
        .unwrap();

    assert!(manager.stored_locks(&1).await.is_empty());
}

#[tokio::test]
async fn unlock_removes_fully_covered_lock_from_store() {
    let manager = manager_with_locks(vec![(1, vec![lock("alice", 10, 20, LockMode::Exclusive)])]);

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(10, 20).unwrap(),
        })
        .await
        .unwrap();

    assert!(manager.stored_locks(&1).await.is_empty());
}

#[tokio::test]
async fn unlock_persists_split_fragments_when_unlocking_middle_of_lock() {
    let manager = manager_with_locks(vec![(1, vec![lock("alice", 0, 30, LockMode::Exclusive)])]);

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(10, 20).unwrap(),
        })
        .await
        .unwrap();

    assert_eq!(
        manager.stored_locks(&1).await,
        vec![lock("alice", 0, 10, LockMode::Exclusive), lock("alice", 20, 30, LockMode::Exclusive),]
    );
}

#[tokio::test]
async fn unlock_leaves_non_overlapping_lock_of_same_owner_unchanged() {
    let existing = lock("alice", 0, 10, LockMode::Shared);
    let manager = manager_with_locks(vec![(1, vec![existing.clone()])]);

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(20, 30).unwrap(),
        })
        .await
        .unwrap();

    assert_eq!(manager.stored_locks(&1).await, vec![existing]);
}

#[tokio::test]
async fn unlock_leaves_locks_of_other_owners_on_same_object_unchanged() {
    let bob_lock = lock("bob", 0, 20, LockMode::Shared);
    let manager = manager_with_locks(vec![(
        1,
        vec![lock("alice", 0, 20, LockMode::Shared), bob_lock.clone()],
    )]);

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
        })
        .await
        .unwrap();

    assert_eq!(manager.stored_locks(&1).await, vec![bob_lock]);
}

#[tokio::test]
async fn unlock_leaves_locks_of_same_owner_on_other_objects_unchanged() {
    let other_object_lock = lock("alice", 0, 20, LockMode::Exclusive);
    let manager = manager_with_locks(vec![
        (1, vec![lock("alice", 0, 20, LockMode::Exclusive)]),
        (2, vec![other_object_lock.clone()]),
    ]);

    manager
        .unlock(UnlockLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 20).unwrap(),
        })
        .await
        .unwrap();

    assert_eq!(manager.stored_locks(&2).await, vec![other_object_lock]);
}
