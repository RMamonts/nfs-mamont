//! NFSv4 virtual file system interface: the [`Vfs`] trait.
//!
//! On-wire types live in [`nfs_mamont_protocol::v4`]. NFSv4 is driven by the
//! single `COMPOUND` procedure that batches many operations in one request;
//! the backend therefore exposes a single [`Vfs::compound`] entry point that
//! consumes the decoded operation array and produces the per-operation results.

use nfs_mamont_protocol::v4::compound;
use nfs_mamont_protocol::Buffer;

use crate::rpc::auth::Credential;

#[trait_variant::make(Send)]
pub trait Vfs<B: Buffer> {
    /// Executes a single NFSv4 COMPOUND procedure.
    ///
    /// `args` carries the client tag, minor version and the ordered array of
    /// operations; implementations run them in order, threading file handle
    /// state across the compound and returning the overall status, echoed tag
    /// and per-operation results.
    async fn compound(
        &self,
        args: compound::Args<B>,
        cred: &Credential,
    ) -> compound::Result<B>;
}