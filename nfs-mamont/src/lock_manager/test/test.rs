#[cfg(test)]
mod tests {
    use crate::lock_manager::manager::LockManager;
    use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
    use crate::lock_manager::store::active_lock::ActiveLock;
    use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
    use crate::lock_manager::store::LockStore;
    use crate::lock_manager::{LockConflict, LockMode, OffsetRange};
    use crate::lock_manager::test_helpers::lock;

    fn manager_with_locks(
        entries: Vec<(u64, Vec<ActiveLock<&'static str>>)>,
    ) -> LockManager<ByFileAndOwnerStore<u64, &'static str>> {
        let mut store = ByFileAndOwnerStore::new();
        for (object, locks) in entries {
            store.replace_object_locks(&object, locks).unwrap();
        }
        LockManager::new(store)
    }

    #[tokio::test]
    async fn test_returns_available_when_store_is_empty() {
        let manager = LockManager::<ByFileAndOwnerStore<u64, &str>>::default();
        let req = TestLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(0, 10).unwrap(),
            mode: LockMode::Exclusive,
        };

        assert_eq!(manager.test(req).await.unwrap(), TestResult::Available);
    }

    #[tokio::test]
    async fn test_returns_available_when_same_owner_holds_overlapping_exclusive_lock() {
        let manager =
            manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Exclusive)])]);
        let req = TestLockRequest {
            object: &1,
            owner: &"alice",
            range: OffsetRange::bounded(5, 15).unwrap(),
            mode: LockMode::Exclusive,
        };

        assert_eq!(manager.test(req).await.unwrap(), TestResult::Available);
    }

    #[tokio::test]
    async fn test_returns_available_when_other_owner_holds_overlapping_shared_lock_and_requested_is_shared(
    ) {
        let manager = manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Shared)])]);
        let req = TestLockRequest {
            object: &1,
            owner: &"bob",
            range: OffsetRange::bounded(10, 30).unwrap(),
            mode: LockMode::Shared,
        };

        assert_eq!(manager.test(req).await.unwrap(), TestResult::Available);
    }

    #[tokio::test]
    async fn test_returns_available_when_conflicting_lock_is_on_different_object() {
        let manager =
            manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Exclusive)])]);
        let req = TestLockRequest {
            object: &2,
            owner: &"bob",
            range: OffsetRange::bounded(0, 20).unwrap(),
            mode: LockMode::Exclusive,
        };

        assert_eq!(manager.test(req).await.unwrap(), TestResult::Available);
    }

    #[tokio::test]
    async fn test_returns_conflict_when_other_owner_holds_overlapping_exclusive_lock() {
        let manager =
            manager_with_locks(vec![(1, vec![lock("alice", 0, 20, LockMode::Exclusive)])]);
        let req = TestLockRequest {
            object: &1,
            owner: &"bob",
            range: OffsetRange::bounded(10, 30).unwrap(),
            mode: LockMode::Shared,
        };

        assert_eq!(
            manager.test(req).await.unwrap(),
            TestResult::Conflict(LockConflict {
                owner: "alice",
                range: OffsetRange::bounded(0, 20).unwrap(),
                mode: LockMode::Exclusive,
            })
        );
    }
}
