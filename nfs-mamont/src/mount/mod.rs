//! `MOUNT` protocol implementation for NFS version 3 as specified in RFC 1813 section 5.0.
//! <https://datatracker.ietf.org/doc/html/rfc1813#section-5.0>.
//!
//! Defines the [`Mount`] service trait and the result wrapper [`MountRes`].
//! The wire types live in [`nfs_mamont_protocol::mount`] and are consumed
//! by the trait methods directly.

use nfs_mamont_protocol::mount::types::{dump, export, mnt, umnt};

use crate::connection_id::ConnectionId;
use crate::rpc::auth::Credential;

/// Wrapper for mount procedure result bodies.
pub enum MountRes {
    Null,
    Mount(Result<mnt::Success, mnt::Fail>),
    Unmount,
    Export(export::Success),
    Dump(dump::Success),
    UnmountAll,
}

#[trait_variant::make(Send)]
pub trait Mount {
    /// Maps a pathname on the server to a NFS version 3 protocol file handle.
    ///
    /// This procedure also results in the server adding a new entry
    /// to its mount list recording that this client has mounted the directory.
    ///
    /// # Parameters:
    /// * `args` --- the arguments for the Mount operation.
    async fn mnt(
        &self,
        args: mnt::Args,
        connection_id: ConnectionId,
        cred: &Credential,
    ) -> Result<mnt::Success, mnt::Fail>;

    /// Removes a mount list entry for the client.
    async fn umnt(&self, args: umnt::Args, connection_id: ConnectionId, cred: &Credential);

    /// Removes all mount list entries for the client.
    async fn umntall(&self, connection_id: ConnectionId, cred: &Credential);

    /// Returns the export list.
    async fn export(&self, cred: &Credential) -> export::Success;

    /// Returns the mount list.
    async fn dump(&self, cred: &Credential) -> dump::Success;
}
