use nfs_mamont::connection_id::ConnectionId;
use nfs_mamont::nlm::procedures::lock::Lock;
use nfs_mamont::nlm::procedures::unlock::Unlock;
use nfs_mamont::nlm::Nlm4Stats;

use crate::nlm::tests::operations::DEFAULT_CRED;
use crate::nlm::tests::{
    make_lock_args_with_block, make_lock_args_without_block, make_unlock_args, FH_DEFAULT,
    LOCK_WHOLE_LENGTH,
};
use crate::nlm::NlmService;

#[tokio::test]
async fn unlock_removes_lock_and_allows_new_lock() {
    let svc = NlmService::new();
    svc.lock(
        make_lock_args_without_block(FH_DEFAULT, true, 0, LOCK_WHOLE_LENGTH, "alice", 100, 0),
        ConnectionId::for_test(1),
        &DEFAULT_CRED,
    )
    .await;
    svc.unlock(
        make_unlock_args(FH_DEFAULT, "alice", 100, 1),
        ConnectionId::for_test(1),
        &DEFAULT_CRED,
    )
    .await;
    let res = svc
        .lock(
            make_lock_args_without_block(FH_DEFAULT, true, 0, LOCK_WHOLE_LENGTH, "bob", 200, 0),
            ConnectionId::for_test(1),
            &DEFAULT_CRED,
        )
        .await;
    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn unlock_on_nonexistent_lock_returns_granted() {
    let svc = NlmService::new();
    let res = svc
        .unlock(
            make_unlock_args(FH_DEFAULT, "nobody", 0, 0),
            ConnectionId::for_test(1),
            &DEFAULT_CRED,
        )
        .await;
    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn unlock_preserves_cookie() {
    let svc = NlmService::new();
    let res = svc
        .unlock(
            make_unlock_args(FH_DEFAULT, "nobody", 0, 99),
            ConnectionId::for_test(1),
            &DEFAULT_CRED,
        )
        .await;
    assert_eq!(res.cookie.raw(), 99);
}

#[tokio::test]
async fn unlock_auto_grants_pending_exclusive() {
    let svc = NlmService::new();
    // Alice holds [0, 100]
    svc.lock(
        make_lock_args_without_block(FH_DEFAULT, true, 0, LOCK_WHOLE_LENGTH, "alice", 100, 0),
        ConnectionId::for_test(1),
        &DEFAULT_CRED,
    )
    .await;
    // Bob blocks on the same range
    let blocked = svc
        .lock(
            make_lock_args_with_block(FH_DEFAULT, true, 0, LOCK_WHOLE_LENGTH, "bob", 200, 0),
            ConnectionId::for_test(1),
            &DEFAULT_CRED,
        )
        .await;
    assert_eq!(blocked.stat, Nlm4Stats::Blocked);
    // Alice unlocks -> Bob should be auto-granted
    svc.unlock(
        make_unlock_args(FH_DEFAULT, "alice", 100, 1),
        ConnectionId::for_test(1),
        &DEFAULT_CRED,
    )
    .await;
    // Charlie should be denied because Bob now holds the lock
    let denied = svc
        .lock(
            make_lock_args_without_block(FH_DEFAULT, true, 0, LOCK_WHOLE_LENGTH, "charlie", 300, 0),
            ConnectionId::for_test(1),
            &DEFAULT_CRED,
        )
        .await;
    assert_eq!(denied.stat, Nlm4Stats::Denied);
}
