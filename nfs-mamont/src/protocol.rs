//! Protocol-level types shared by the task dispatcher, the XDR codec and the
//! vfs data path.
//!
//! [`ProcResult`] is the tagged union of the top-level results of the RPC
//! programs this server speaks; [`ProcReply`] wraps it with the transaction id
//! and the RPC-level error. The dispatcher builds replies, the serializer turns
//! them into XDR bytes — neither side has to know the other.
//!
//! [`Buffer`] is the byte buffer contract the codec and the vfs data path
//! operate on. Buffers are allocated by [`crate::allocator::Allocator`], so
//! this module only names their shape, not the allocator itself.

use crate::mount::MountRes;
use crate::nlm::NlmRes;
use crate::rpc::Error;
use crate::vfs::NfsRes;

/// Abstract byte buffer used by the codec and the vfs data path.
///
/// Implementations provide chunked read/write access to the allocated memory.
/// Buffers are produced by [`crate::allocator::Allocator`], which is free to
/// pool, slice or freshly allocate them; the protocol layer only needs the
/// byte access contract.
pub trait Buffer: Send + Sync {
    /// Returns an iterator over read-only byte chunks of this buffer.
    fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_;

    /// Returns an iterator over mutable byte chunks of this buffer.
    fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_;

    /// Returns the total number of bytes in the buffer.
    fn len(&self) -> usize;

    /// Returns `true` if the buffer is empty.
    fn is_empty(&self) -> bool;

    /// Returns how much allocator memory the buffer holds, at least [`Self::len`]: a pool
    /// of whole buffers serves a short request with a full one. Limits on allocator
    /// memory count this. The default suits allocators that allocate exactly what is
    /// asked.
    fn footprint(&self) -> usize {
        self.len()
    }

    /// Creates an empty, zero-length buffer with no backing memory.
    fn empty() -> Self
    where
        Self: Sized;
}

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
