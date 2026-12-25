use crate::nlm::cookie::Cookie;
use crate::nlm::procedures::lock::Lock;
use crate::nlm::procedures::test::Test;
use crate::nlm::Nlm4Stats;

use super::helpers::{
    connection_id, cred, lock_args, make_handler, nlm_lock, opaque_handle, test_args,
};

#[tokio::test]
async fn test_grants_with_no_holder_when_range_is_free() {
    let handler = make_handler();
    let args = test_args(1, true, nlm_lock(1, "client-a", b"oh-a", 100, 0, 50));

    let res = handler.test(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.test_stat.stat, Nlm4Stats::Granted);
    assert!(res.test_stat.holder.is_none());
}

#[tokio::test]
async fn test_echoes_request_cookie() {
    let handler = make_handler();
    let args = test_args(42, false, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.test(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(42));
}

#[tokio::test]
async fn test_does_not_conflict_with_own_exclusive_lock() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 42, 0, 100)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .test(
            test_args(2, true, nlm_lock(1, "client-a", b"oh-a", 42, 10, 20)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    assert_eq!(res.test_stat.stat, Nlm4Stats::Granted);
    assert!(res.test_stat.holder.is_none());
}

#[tokio::test]
async fn test_returns_denied_with_conflicting_holder_metadata() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 42, 10, 20)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .test(
            test_args(2, false, nlm_lock(1, "client-b", b"oh-b", 99, 25, 10)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.test_stat.stat, Nlm4Stats::Denied);
    let holder = res.test_stat.holder.expect("denied test reply must carry conflicting holder");
    assert!(holder.exclusive);
    assert_eq!(holder.system_identifier, 42);
    assert_eq!(holder.opaque_handle, opaque_handle(b"oh-a"));
    assert_eq!(holder.lock_offset, 10);
    assert_eq!(holder.lock_length, 20);
}

#[tokio::test]
async fn test_encodes_unbounded_conflicting_lock_length_as_zero() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, false, nlm_lock(1, "client-a", b"oh-a", 7, 100, 0)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .test(
            test_args(2, true, nlm_lock(1, "client-b", b"oh-b", 8, 500, 10)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    let holder = res.test_stat.holder.expect("conflict must include holder");
    assert!(!holder.exclusive);
    assert_eq!(holder.lock_offset, 100);
    assert_eq!(holder.lock_length, 0);
}

#[tokio::test]
async fn test_returns_fbig_without_holder_on_range_overflow() {
    let handler = make_handler();
    let args = test_args(99, true, nlm_lock(1, "client-a", b"oh-a", 1, u64::MAX, 1));

    let res = handler.test(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(99));
    assert_eq!(res.test_stat.stat, Nlm4Stats::Fbig);
    assert!(res.test_stat.holder.is_none());
}
