use crate::nlm::cookie::Cookie;
use crate::nlm::procedures::lock::Lock;
use crate::nlm::procedures::unlock::Unlock;
use crate::nlm::Nlm4Stats;

use super::helpers::{connection_id, cred, lock_args, make_handler, nlm_lock, unlock_args};

#[tokio::test]
async fn unlock_echoes_request_cookie() {
    let handler = make_handler();
    let args = unlock_args(55, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.unlock(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(55));
}

#[tokio::test]
async fn unlock_grants_when_no_matching_lock_exists() {
    let handler = make_handler();
    let args = unlock_args(1, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.unlock(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn unlock_releases_lock_across_different_tcp_ports_of_same_host() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 42, 0, 100)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    // Different ephemeral port on the same client host (TCP reconnect).
    handler
        .unlock(
            unlock_args(2, nlm_lock(1, "client-a", b"oh-a", 42, 0, 100)),
            connection_id(1, 50000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(3, true, nlm_lock(1, "client-b", b"oh-b", 99, 0, 100)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn unlock_allows_another_owner_to_lock_released_middle_subrange() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 1, 0, 30)),
            connection_id(1, 40000),
            &c,
        )
        .await;
    handler
        .unlock(
            unlock_args(2, nlm_lock(1, "client-a", b"oh-a", 1, 10, 10)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(3, true, nlm_lock(1, "client-b", b"oh-b", 2, 10, 10)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Granted);
}

#[tokio::test]
async fn unlock_keeps_remaining_edges_locked_after_middle_unlock() {
    let handler = make_handler();
    let c = cred();

    handler
        .lock(
            lock_args(1, true, nlm_lock(1, "client-a", b"oh-a", 1, 0, 30)),
            connection_id(1, 40000),
            &c,
        )
        .await;
    handler
        .unlock(
            unlock_args(2, nlm_lock(1, "client-a", b"oh-a", 1, 10, 10)),
            connection_id(1, 40000),
            &c,
        )
        .await;

    let res = handler
        .lock(
            lock_args(3, true, nlm_lock(1, "client-b", b"oh-b", 2, 0, 10)),
            connection_id(2, 40001),
            &c,
        )
        .await;

    assert_eq!(res.stat, Nlm4Stats::Denied);
}

#[tokio::test]
async fn unlock_returns_fbig_on_range_overflow() {
    let handler = make_handler();
    let args = unlock_args(99, nlm_lock(1, "client-a", b"oh-a", 1, u64::MAX, 1));

    let res = handler.unlock(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(99));
    assert_eq!(res.stat, Nlm4Stats::Fbig);
}
