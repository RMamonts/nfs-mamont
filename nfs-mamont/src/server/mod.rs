//! Accepts client connections and runs the MOUNT, NLM and NFSv3 protocol tasks.

#[cfg(test)]
mod tests;

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tracing::{info, warn};

use nfs_mamont_protocol::Buffer;

use crate::allocator::Allocator;
use crate::consts::socket::{
    ACCEPT_ERROR_BACKOFF, ACCEPT_ERROR_EBADF, ACCEPT_ERROR_EINVAL, ACCEPT_ERROR_ENOTSOCK,
};
use crate::context::ServerContext;
use crate::limits::admission::Admission;
use crate::mount::Mount;
use crate::nlm::Nlm;
use crate::rpcbind;
use crate::task::connection;
use crate::task::global::mount::MountTask;
use crate::task::global::nlm::nlm_task::NlmTask;
use crate::task::global::vfs::VfsManager;
use crate::vfs::v3::Vfs;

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
    /// Whether an accept loop of this server is currently running. Shared by all
    /// clones: a server runs a single accept loop, see [`Server::start`].
    running: Arc<AtomicBool>,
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
        Self {
            context,
            mount_service,
            nlm_service,
            rpcbind: true,
            shutdown,
            shutdown_rx,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Registers the NFS, MOUNT and NLM services with the local rpcbind, or not.
    ///
    /// On by default, matching [`Server::new`] behavior. When on, [`Server::start`]
    /// publishes the services on the port of the listener, and unpublishes them on
    /// exit. A registration failure is only logged: the server keeps running.
    pub fn with_rpcbind(mut self, enabled: bool) -> Self {
        self.rpcbind = enabled;
        self
    }

    /// Starts the server on `listener`, accepting client connections until
    /// [`Server::stop`] is called.
    ///
    /// The accept loop runs in its own task, so the server can be stopped from
    /// the caller's task. A stop before the start makes the server exit as soon as
    /// it is started. Connections accepted before the stop are not closed:
    /// they wind down when their clients close them.
    ///
    /// The server keeps running on its own; the error of the accept loop is
    /// logged rather than awaited by the caller. An `accept` error from which
    /// the listener cannot recover, such as `EBADF`, stops the server with a
    /// `warn`; a stop via [`Server::stop`] is the normal way to end it.
    ///
    /// A server runs a single accept loop: starting a server whose loop is
    /// already running is a no-op with a `warn`.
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

        // A server runs a single accept loop. Another clone has already started
        // this server: do not start a second loop, which would both accept on
        // its own port and fight over the rpcbind registrations.
        if self.running.swap(true, Ordering::AcqRel) {
            warn!("the server is already running; the second start is ignored");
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

        self.running.store(false, Ordering::Release);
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
            running: Arc::clone(&self.running),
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
