//! Accepts client connections and runs the MOUNT, NLM and NFSv3 protocol tasks.

use std::io;
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tracing::{info, warn};

use crate::allocator::Allocator;
use crate::consts::socket::{
    ACCEPT_ERROR_BACKOFF, ACCEPT_ERROR_EBADF, ACCEPT_ERROR_EINVAL, ACCEPT_ERROR_ENOTSOCK,
};
use crate::context::ServerContext;
use crate::limits::admission::Admission;
use crate::mount::Mount;
use crate::nlm::Nlm;
use crate::protocol::Buffer;
use crate::rpcbind;
use crate::task::connection;
use crate::task::global::mount::MountTask;
use crate::task::global::nlm::nlm_task::NlmTask;
use crate::task::global::vfs::VfsManager;
use crate::vfs::Vfs;

/// Owns the [`ServerContext`] and the MOUNT and NLM services, and runs the server
/// until [`Server::stop`] is called.
///
/// Configure with [`Server::with_rpcbind`], start with [`Server::start`], stop with
/// [`Server::stop`]. A clone shares the same server: any clone can start it and stop
/// it.
pub struct Server<A, B, M, N, V>
where
    A: Allocator<Buffer = B> + Send + Sync + 'static,
    B: Buffer + 'static,
    M: Mount + Send + Sync + 'static,
    N: Nlm + Send + Sync + 'static,
    V: Vfs<B> + Send + Sync + 'static,
{
    /// Shared server resources: allocator, backends and limits.
    context: ServerContext<A, V, B>,
    /// Service handling the MOUNT program.
    mount_service: Arc<M>,
    /// Service handling the NLM program.
    nlm_service: Arc<N>,
    /// Whether the server registers itself with the local rpcbind.
    rpcbind: bool,
    /// The stop signal: `false` while the server is to run, `true` from
    /// [`Server::stop`] on.
    shutdown: watch::Sender<bool>,
    /// The other end of the stop signal, kept so that a stop before the start is
    /// remembered.
    shutdown_rx: watch::Receiver<bool>,
}

impl<A, B, M, N, V> Server<A, B, M, N, V>
where
    A: Allocator<Buffer = B> + Send + Sync + 'static,
    B: Buffer + 'static,
    M: Mount + Send + Sync + 'static,
    N: Nlm + Send + Sync + 'static,
    V: Vfs<B> + Send + Sync + 'static,
{
    /// Creates a server with the given context and services.
    ///
    /// # Parameters
    /// * `context` — the shared server resources, see [`ServerContext`].
    /// * `mount_service` — the implementation of the MOUNT program.
    /// * `nlm_service` — the implementation of the NLM program.
    pub fn new(
        context: ServerContext<A, V, B>,
        mount_service: Arc<M>,
        nlm_service: Arc<N>,
    ) -> Self {
        let (shutdown, shutdown_rx) = watch::channel(false);
        Self { context, mount_service, nlm_service, rpcbind: false, shutdown, shutdown_rx }
    }

    /// Registers the NFS, MOUNT and NLM services with the local rpcbind, or not.
    ///
    /// Off by default. When on, [`Server::start`] publishes the services on the port
    /// of the listener, so that clients do not need the `port=` and `mountport=`
    /// options, and unpublishes them on exit. A registration failure is only logged:
    /// the server keeps running.
    pub fn with_rpcbind(mut self, enabled: bool) -> Self {
        self.rpcbind = enabled;
        self
    }

    /// Starts the server on `listener`, accepting client connections until
    /// [`Server::stop`] is called.
    ///
    /// The accept loop runs in its own task, so the server can be stopped from
    /// the caller's task. A stop before the start makes the server exit as soon as
    /// it is started. Connections accepted before the stop are not closed by it:
    /// they wind down when their clients close them.
    ///
    /// The server keeps running on its own; the error of the accept loop is
    /// logged rather than awaited by the caller. An `accept` error from which
    /// the listener cannot recover, such as `EBADF`, stops the server with a
    /// `warn`; a stop via [`Server::stop`] is the normal way to end it.
    /// Starting an already running server starts another accept loop on the new
    /// listener — the loops share the stop signal, so a single
    /// [`Server::stop`] stops them all.
    pub fn start(&self, listener: TcpListener) {
        let server = self.clone();
        tokio::spawn(async move {
            if let Err(error) = server.run(listener).await {
                warn!(error = %error, "the server stopped with an error");
            }
        });
    }

    /// Stops the server started by [`Server::start`].
    ///
    /// Idempotent, and safe before the server is started: a server stopped in
    /// advance exits as soon as it is started.
    pub fn stop(&self) {
        let _ = self.shutdown.send(true);
    }

    /// Runs the accept loop until [`Server::stop`] is called.
    async fn run(self, listener: TcpListener) -> io::Result<()> {
        let port = listener.local_addr()?.port();

        // A stop before the start has set the signal already: do not even start.
        let mut shutdown = self.shutdown_rx.clone();
        if *shutdown.borrow() {
            return Ok(());
        }

        let (mount_task, mount_sender) = MountTask::new(self.mount_service);
        mount_task.spawn();

        let (nlm_task, nlm_sender) = NlmTask::new(self.nlm_service);
        nlm_task.spawn();

        // Dropped when the server stops, which closes the pool's queues.
        let vfs_manager = VfsManager::new(self.context.backends(), self.context.limits());

        // Publish the NFS/MOUNT/NLM services to the local rpcbind.
        if self.rpcbind {
            match rpcbind::register(port).await {
                Ok(()) => info!(port, "registered NFS/MOUNT/NLM services with rpcbind"),
                Err(err) => warn!(
                    port,
                    error = %err,
                    "failed to register with rpcbind; clients must pass port=/mountport= options"
                ),
            }
        }

        let admission = Admission::new(self.context.limits());

        let accept_result = loop {
            tokio::select! {
                accepted = admission.accept(&listener) => {
                    match accepted {
                        Ok((socket, pass)) => {
                            connection::new(
                                socket,
                                mount_sender.clone(),
                                nlm_sender.clone(),
                                vfs_manager.sender(),
                                &self.context,
                                pass,
                            );
                        }
                        Err(err) if is_fatal_accept_error(&err) => break Err(err),
                        Err(err) => {
                            warn!(error = %err, "accept failed, retrying");
                            tokio::time::sleep(ACCEPT_ERROR_BACKOFF).await;
                        }
                    }
                }
                _ = shutdown.changed() => break Ok(()),
            }
        };

        if self.rpcbind {
            let _ = rpcbind::unregister(port).await;
        }

        accept_result
    }
}

impl<A, B, M, N, V> Clone for Server<A, B, M, N, V>
where
    A: Allocator<Buffer = B> + Send + Sync + 'static,
    B: Buffer + 'static,
    M: Mount + Send + Sync + 'static,
    N: Nlm + Send + Sync + 'static,
    V: Vfs<B> + Send + Sync + 'static,
{
    /// Clones the shared view of the same server: the services and the context are
    /// shared, the stop signal is common to all clones.
    fn clone(&self) -> Self {
        Self {
            context: self.context.clone(),
            mount_service: Arc::clone(&self.mount_service),
            nlm_service: Arc::clone(&self.nlm_service),
            rpcbind: self.rpcbind,
            shutdown: self.shutdown.clone(),
            shutdown_rx: self.shutdown_rx.clone(),
        }
    }
}

/// Returns `true` for `accept` errors after which the listener is unusable.
fn is_fatal_accept_error(err: &io::Error) -> bool {
    match err.raw_os_error() {
        Some(errno) => {
            errno == ACCEPT_ERROR_EBADF
                || errno == ACCEPT_ERROR_EINVAL
                || errno == ACCEPT_ERROR_ENOTSOCK
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;

    use super::Server;
    use crate::allocator::Allocator;
    use crate::connection_id::ConnectionId;
    use crate::context::ServerContext;
    use crate::mount::{dump, export, mnt, umnt, umntall};
    use crate::nlm::procedures::{cancel, lock, test, unlock};
    use crate::protocol::Buffer;
    use crate::rpc::auth::Credential;
    use crate::vfs::access;
    use crate::vfs::commit;
    use crate::vfs::create;
    use crate::vfs::fs_info;
    use crate::vfs::fs_stat;
    use crate::vfs::get_attr;
    use crate::vfs::link;
    use crate::vfs::lookup;
    use crate::vfs::mk_dir;
    use crate::vfs::mk_node;
    use crate::vfs::path_conf;
    use crate::vfs::read;
    use crate::vfs::read_dir;
    use crate::vfs::read_dir_plus;
    use crate::vfs::read_link;
    use crate::vfs::remove;
    use crate::vfs::rename;
    use crate::vfs::rm_dir;
    use crate::vfs::set_attr;
    use crate::vfs::symlink;
    use crate::vfs::write;

    /// How many NFS procedures the test server may run at the same time.
    const VFS_CONCURRENCY: usize = 1;

    /// Test buffer of a `Vec` of bytes.
    struct TestBuffer(Vec<u8>);

    impl Buffer for TestBuffer {
        fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_ {
            std::iter::once(&self.0[..])
        }

        fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_ {
            std::iter::once(&mut self.0[..])
        }

        fn len(&self) -> usize {
            self.0.len()
        }

        fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        fn empty() -> Self {
            TestBuffer(Vec::new())
        }
    }

    struct TestAllocator;

    impl Allocator for TestAllocator {
        type Buffer = TestBuffer;

        async fn allocate(&self, size: NonZeroUsize) -> Option<TestBuffer> {
            Some(TestBuffer(vec![0; size.get()]))
        }

        fn capacity(&self) -> NonZeroUsize {
            NonZeroUsize::new(1 << 20).unwrap()
        }
    }

    /// A `Vfs` the tests never call: no request is run through the server.
    struct NullVfs;

    impl access::Access for NullVfs {
        async fn access(
            &self,
            _args: access::Args,
            _cred: &Credential,
        ) -> Result<access::Success, access::Fail> {
            unimplemented!()
        }
    }

    impl commit::Commit for NullVfs {
        async fn commit(
            &self,
            _args: commit::Args,
            _cred: &Credential,
        ) -> Result<commit::Success, commit::Fail> {
            unimplemented!()
        }
    }

    impl create::Create for NullVfs {
        async fn create(
            &self,
            _args: create::Args,
            _cred: &Credential,
        ) -> Result<create::Success, create::Fail> {
            unimplemented!()
        }
    }

    impl fs_info::FsInfo for NullVfs {
        async fn fs_info(
            &self,
            _args: fs_info::Args,
            _cred: &Credential,
        ) -> Result<fs_info::Success, fs_info::Fail> {
            unimplemented!()
        }
    }

    impl fs_stat::FsStat for NullVfs {
        async fn fs_stat(
            &self,
            _args: fs_stat::Args,
            _cred: &Credential,
        ) -> Result<fs_stat::Success, fs_stat::Fail> {
            unimplemented!()
        }
    }

    impl get_attr::GetAttr for NullVfs {
        async fn get_attr(
            &self,
            _args: get_attr::Args,
            _cred: &Credential,
        ) -> Result<get_attr::Success, get_attr::Fail> {
            unimplemented!()
        }
    }

    impl link::Link for NullVfs {
        async fn link(
            &self,
            _args: link::Args,
            _cred: &Credential,
        ) -> Result<link::Success, link::Fail> {
            unimplemented!()
        }
    }

    impl lookup::Lookup for NullVfs {
        async fn lookup(
            &self,
            _args: lookup::Args,
            _cred: &Credential,
        ) -> Result<lookup::Success, lookup::Fail> {
            unimplemented!()
        }
    }

    impl mk_dir::MkDir for NullVfs {
        async fn mk_dir(
            &self,
            _args: mk_dir::Args,
            _cred: &Credential,
        ) -> Result<mk_dir::Success, mk_dir::Fail> {
            unimplemented!()
        }
    }

    impl mk_node::MkNode for NullVfs {
        async fn mk_node(
            &self,
            _args: mk_node::Args,
            _cred: &Credential,
        ) -> Result<mk_node::Success, mk_node::Fail> {
            unimplemented!()
        }
    }

    impl path_conf::PathConf for NullVfs {
        async fn path_conf(
            &self,
            _args: path_conf::Args,
            _cred: &Credential,
        ) -> Result<path_conf::Success, path_conf::Fail> {
            unimplemented!()
        }
    }

    impl read::Read<TestBuffer> for NullVfs {
        async fn read(
            &self,
            _args: read::Args,
            _data: TestBuffer,
            _cred: &Credential,
        ) -> Result<read::Success<TestBuffer>, read::Fail> {
            unimplemented!()
        }
    }

    impl read_dir::ReadDir for NullVfs {
        async fn read_dir(
            &self,
            _args: read_dir::Args,
            _cred: &Credential,
        ) -> Result<read_dir::Success, read_dir::Fail> {
            unimplemented!()
        }
    }

    impl read_dir_plus::ReadDirPlus for NullVfs {
        async fn read_dir_plus(
            &self,
            _args: read_dir_plus::Args,
            _cred: &Credential,
        ) -> Result<read_dir_plus::Success, read_dir_plus::Fail> {
            unimplemented!()
        }
    }

    impl read_link::ReadLink for NullVfs {
        async fn read_link(
            &self,
            _args: read_link::Args,
            _cred: &Credential,
        ) -> Result<read_link::Success, read_link::Fail> {
            unimplemented!()
        }
    }

    impl remove::Remove for NullVfs {
        async fn remove(
            &self,
            _args: remove::Args,
            _cred: &Credential,
        ) -> Result<remove::Success, remove::Fail> {
            unimplemented!()
        }
    }

    impl rename::Rename for NullVfs {
        async fn rename(
            &self,
            _args: rename::Args,
            _cred: &Credential,
        ) -> Result<rename::Success, rename::Fail> {
            unimplemented!()
        }
    }

    impl rm_dir::RmDir for NullVfs {
        async fn rm_dir(
            &self,
            _args: rm_dir::Args,
            _cred: &Credential,
        ) -> Result<rm_dir::Success, rm_dir::Fail> {
            unimplemented!()
        }
    }

    impl set_attr::SetAttr for NullVfs {
        async fn set_attr(
            &self,
            _args: set_attr::Args,
            _cred: &Credential,
        ) -> Result<set_attr::Success, set_attr::Fail> {
            unimplemented!()
        }
    }

    impl symlink::Symlink for NullVfs {
        async fn symlink(
            &self,
            _args: symlink::Args,
            _cred: &Credential,
        ) -> Result<symlink::Success, symlink::Fail> {
            unimplemented!()
        }
    }

    impl write::Write<TestBuffer> for NullVfs {
        async fn write(
            &self,
            _args: write::Args<TestBuffer>,
            _cred: &Credential,
        ) -> Result<write::Success, write::Fail> {
            unimplemented!()
        }
    }

    /// A `Mount` the tests never call: no request is run through the server.
    struct NullMount;

    impl mnt::Mnt for NullMount {
        async fn mnt(
            &self,
            _args: mnt::Args,
            _connection_id: ConnectionId,
            _cred: &Credential,
        ) -> Result<mnt::Success, mnt::Fail> {
            unimplemented!()
        }
    }

    impl umnt::Umnt for NullMount {
        async fn umnt(&self, _args: umnt::Args, _connection_id: ConnectionId, _cred: &Credential) {
            unimplemented!()
        }
    }

    impl umntall::Umntall for NullMount {
        async fn umntall(&self, _connection_id: ConnectionId, _cred: &Credential) {
            unimplemented!()
        }
    }

    impl export::Export for NullMount {
        async fn export(&self, _cred: &Credential) -> export::Success {
            unimplemented!()
        }
    }

    impl dump::Dump for NullMount {
        async fn dump(&self, _cred: &Credential) -> dump::Success {
            unimplemented!()
        }
    }

    /// An `Nlm` the tests never call: no request is run through the server.
    struct NullNlm;

    impl lock::Lock for NullNlm {
        async fn lock(&self, _args: lock::Nlm4LockArgs, _cred: &Credential) -> lock::Nlm4LockRes {
            unimplemented!()
        }
    }

    impl unlock::Unlock for NullNlm {
        async fn unlock(
            &self,
            _args: unlock::Nlm4UnlockArgs,
            _cred: &Credential,
        ) -> unlock::Nlm4UnlockRes {
            unimplemented!()
        }
    }

    impl test::Test for NullNlm {
        async fn test(&self, _args: test::Nlm4TestArgs, _cred: &Credential) -> test::Nlm4TestRes {
            unimplemented!()
        }
    }

    impl cancel::Cancel for NullNlm {
        async fn cancel(
            &self,
            _args: cancel::Nlm4CancelArgs,
            _cred: &Credential,
        ) -> cancel::Nlm4CancelRes {
            unimplemented!()
        }
    }

    /// A server with the stub services of this module.
    fn test_server() -> Server<TestAllocator, TestBuffer, NullMount, NullNlm, NullVfs> {
        Server::new(
            ServerContext::new(
                Arc::new(TestAllocator),
                NonZeroUsize::new(VFS_CONCURRENCY).unwrap(),
            ),
            Arc::new(NullMount),
            Arc::new(NullNlm),
        )
    }

    /// Runs the accept loop of `server` in a task, stops the server after a short
    /// delay and asserts the loop exits in time.
    async fn run_and_shut_down(
        server: Server<TestAllocator, TestBuffer, NullMount, NullNlm, NullVfs>,
    ) {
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
}
