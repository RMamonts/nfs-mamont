//! Top-level RPC program results and reply metadata.
//!
//! The dispatcher builds these, the serializer turns them into XDR bytes —
//! neither side has to know the other.

use nfs_mamont_protocol::Buffer;

/// Tagged union of top-level RPC program results supported by this server.
pub enum ProcResult<B: Buffer> {
    Nfs3(Box<crate::vfs::v3::NfsRes<B>>),
    Mount(Box<crate::mount::MountRes>),
    Nlm4(Box<crate::nlm::NlmRes>),
}

/// RPC reply metadata plus a typed result to be serialized.
pub struct ProcReply<B: Buffer> {
    pub xid: u32,
    pub proc_result: Result<ProcResult<B>, crate::rpc::Error>,
}
