//! Protocol-level types shared by the task dispatcher and the XDR serializer.
//!
//! [`ProcResult`] is the tagged union of the top-level results of the RPC
//! programs this server speaks; [`ProcReply`] wraps it with the transaction id
//! and the RPC-level error. The dispatcher builds replies, the serializer turns
//! them into XDR bytes — neither side has to know the other.

use crate::allocator::Buffer;
use crate::mount::MountRes;
use crate::nlm::NlmRes;
use crate::rpc::Error;
use crate::vfs::NfsRes;

/// Tagged union of top-level RPC program results supported by this server.
pub enum ProcResult<B: Buffer> {
    Nfs3(Box<NfsRes<B>>),
    Mount(Box<MountRes>),
    Nlm4(Box<NlmRes>),
}

/// RPC reply metadata plus a typed result to be serialized.
pub struct ProcReply<B: Buffer> {
    pub xid: u32,
    pub proc_result: Result<ProcResult<B>, Error>,
}
