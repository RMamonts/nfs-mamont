use crate::nlm::cookie::Cookie;
use crate::nlm::procedures::cancel::Cancel;
use crate::nlm::Nlm4Stats;

use super::helpers::{cancel_args, connection_id, cred, make_handler, nlm_lock};

#[tokio::test]
async fn cancel_echoes_request_cookie() {
    let handler = make_handler();
    let args = cancel_args(88, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.cancel(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(88));
}

#[tokio::test]
async fn cancel_returns_denied_when_no_pending_request_exists() {
    let handler = make_handler();
    let args = cancel_args(1, nlm_lock(1, "client-a", b"oh-a", 1, 0, 10));

    let res = handler.cancel(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.stat, Nlm4Stats::Denied);
}

#[tokio::test]
async fn cancel_returns_fbig_on_range_overflow() {
    let handler = make_handler();
    let args = cancel_args(99, nlm_lock(1, "client-a", b"oh-a", 1, u64::MAX, 1));

    let res = handler.cancel(args, connection_id(1, 40000), &cred()).await;

    assert_eq!(res.cookie, Cookie::new(99));
    assert_eq!(res.stat, Nlm4Stats::Fbig);
}
