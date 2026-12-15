use crate::nlm::cookie::Cookie;
use crate::nlm::procedures::lock::Lock;
use crate::nlm::Nlm4Stats;

use super::helpers::{connection_id, cred, lock_args, make_handler, nlm_lock};

#[tokio::test]
async fn lock_echoes_request_cookie() {
    let handler = make_handler();
    let args = lock_args(77, true, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.lock(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(77));
}

#[tokio::test]
async fn lock_grants_overlapping_shared_locks_to_different_owners() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, false, nlm_lock(1, "client-a", b"oh-a", 1, 0, 50)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(2, false, nlm_lock(1, "client-b", b"oh-b", 2, 25, 50)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn lock_denies_conflicting_request_from_another_owner() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 1, 0, 50)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(2, false, nlm_lock(1, "client-b", b"oh-b", 2, 10, 10)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Denied);
}

#[tokio::test]
async fn lock_distinguishes_identical_client_tuple_from_different_hosts() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "localhost", b"same-oh", 100, 0, 50)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(2, true, nlm_lock(1, "localhost", b"same-oh", 100, 0, 50)),
            connection_id(2, 40000),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Denied);
}

#[tokio::test]
async fn lock_returns_fbig_on_range_overflow() {
    let handler = make_handler();
    let args = lock_args(99, true, nlm_lock(1, "client-a", b"oh-a", 1, u64::MAX, 10));

    let res = handler.lock(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(99));
    assert_eq!(res.stat, Nlm4Stats::Fbig);
}
