//! Tests of the server accept loop and shutdown, over the loopback socket.
//!
//! The `Vfs`, `Mount` and `Nlm` services are [`crate::test_util`] stubs that are
//! never called.

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

use crate::context::ServerContext;
use crate::test_util::{NullMount, NullNlm, NullVfs, TestAllocator, TestBuffer};

use super::Server;

/// How many NFS procedures the test server may run at the same time.
const VFS_CONCURRENCY: usize = 1;

/// A server with the stub services of this module.
fn test_server() -> Server<TestAllocator, TestBuffer, NullMount, NullNlm, NullVfs> {
    Server::new(
        ServerContext::new(Arc::new(TestAllocator), NonZeroUsize::new(VFS_CONCURRENCY).unwrap()),
        Arc::new(NullMount),
        Arc::new(NullNlm),
    )
}

/// Runs the accept loop of `server` in a task, stops the server after a short
/// delay and asserts the loop exits in time.
async fn run_and_shut_down(server: Server<TestAllocator, TestBuffer, NullMount, NullNlm, NullVfs>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let run = tokio::spawn(server.clone().run(listener));

    tokio::time::sleep(Duration::from_millis(50)).await;
    server.stop();

    assert!(
        timeout(Duration::from_secs(5), run).await.unwrap().unwrap().is_ok(),
        "the server did not stop within the timeout"
    );
}

#[tokio::test]
async fn the_server_stops_when_stop_is_called() {
    run_and_shut_down(test_server()).await;
}

#[tokio::test]
async fn the_server_accepts_a_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = test_server();
    let run = tokio::spawn(server.clone().run(listener));

    // The client connects, so that the accept loop gets a socket before the stop.
    let client = TcpStream::connect(addr).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    server.stop();

    assert!(
        timeout(Duration::from_secs(5), run).await.unwrap().unwrap().is_ok(),
        "the server did not stop within the timeout"
    );
    drop(client);
}

#[tokio::test]
async fn the_server_with_rpcbind_on_runs_where_rpcbind_is_absent() {
    // Registration failure is logged, not fatal; with a local rpcbind the test
    // registers the random port and unregisters it at the stop.
    run_and_shut_down(test_server().with_rpcbind(true)).await;
}

#[tokio::test]
async fn the_server_registers_with_rpcbind_by_default() {
    // `Server::new` keeps the `handle_forever` default: services are published
    // with the local rpcbind unless disabled via `with_rpcbind(false)`.
    assert!(test_server().rpcbind);
}

#[tokio::test]
async fn the_second_accept_loop_is_ignored() {
    // A server runs a single accept loop: a concurrent start on another
    // listener returns without accepting, so it can neither steal the rpcbind
    // registrations nor unregister them while the first loop is running.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let other = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let server = test_server();
    let first = tokio::spawn(server.clone().run(listener));

    // Give the first loop time to reach the accept loop.
    tokio::time::sleep(Duration::from_millis(50)).await;

    let second = tokio::spawn(server.clone().run(other));
    assert!(
        timeout(Duration::from_secs(5), second).await.unwrap().unwrap().is_ok(),
        "the second start should be a no-op"
    );

    server.stop();
    assert!(
        timeout(Duration::from_secs(5), first).await.unwrap().unwrap().is_ok(),
        "the first loop should stop on the stop signal"
    );
}

#[tokio::test]
async fn the_server_stopped_before_start_exits_immediately() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let server = test_server();
    server.stop();
    let run = tokio::spawn(server.clone().run(listener));

    assert!(
        timeout(Duration::from_secs(5), run).await.unwrap().unwrap().is_ok(),
        "a server stopped before start should exit immediately"
    );
}
