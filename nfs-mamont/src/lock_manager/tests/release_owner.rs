use crate::lock_manager::manager::LockManager;
use crate::lock_manager::ops::release_owner::ReleaseOwner;
use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::lock_manager::test_helpers::lock;
use crate::lock_manager::tests::manager_with_locks;
use crate::lock_manager::LockMode;

#[tokio::test]
async fn release_owner_succeeds_when_store_is_empty() {
    let manager = LockManager::<ByFileAndOwnerStore<u64, &str>>::default();

    manager.release_owner(&"alice").await.unwrap();

    assert!(manager.stored_locks(&1).await.is_empty());
}

#[tokio::test]
async fn release_owner_is_noop_for_unknown_owner() {
    let bob_lock = lock("bob", 0, 20, LockMode::Exclusive);
    let manager = manager_with_locks(vec![(1, vec![bob_lock.clone()])]);

    manager.release_owner(&"alice").await.unwrap();

    assert_eq!(manager.stored_locks(&1).await, vec![bob_lock]);
}

#[tokio::test]
async fn release_owner_removes_all_locks_of_owner_on_single_object() {
    let manager = manager_with_locks(vec![(
        1,
        vec![lock("alice", 0, 10, LockMode::Shared), lock("alice", 20, 30, LockMode::Exclusive)],
    )]);

    manager.release_owner(&"alice").await.unwrap();

    assert!(manager.stored_locks(&1).await.is_empty());
}

#[tokio::test]
async fn release_owner_removes_locks_of_owner_across_multiple_objects() {
    let manager = manager_with_locks(vec![
        (1, vec![lock("alice", 0, 10, LockMode::Exclusive)]),
        (2, vec![lock("alice", 10, 20, LockMode::Shared)]),
    ]);

    manager.release_owner(&"alice").await.unwrap();

    assert!(manager.stored_locks(&1).await.is_empty());
    assert!(manager.stored_locks(&2).await.is_empty());
}

#[tokio::test]
async fn release_owner_leaves_locks_of_other_owners_unchanged() {
    let bob_lock_obj1 = lock("bob", 0, 20, LockMode::Shared);
    let bob_lock_obj2 = lock("bob", 10, 30, LockMode::Exclusive);
    let manager = manager_with_locks(vec![
        (1, vec![lock("alice", 0, 20, LockMode::Shared), bob_lock_obj1.clone()]),
        (2, vec![bob_lock_obj2.clone()]),
    ]);

    manager.release_owner(&"alice").await.unwrap();

    assert_eq!(manager.stored_locks(&1).await, vec![bob_lock_obj1]);
    assert_eq!(manager.stored_locks(&2).await, vec![bob_lock_obj2]);
}
