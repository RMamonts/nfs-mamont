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
//!
//! The rest of the module carries the on-wire data model of NFSv3: `fattr3`
//! attributes ([`Attr`], [`Type`], [`Time`], [`Device`], [`WccAttr`], [`WccData`])
//! and the `nfsstat3` status codes ([`Error`], [`STATUS_OK`]). The vfs module
//! re-exports them, so service implementations keep using the familiar paths.

mod attr;
mod buffer;
mod reply;
mod status;

pub use attr::{Attr, Device, Time, Type, WccAttr, WccData};
pub use buffer::Buffer;
pub use reply::{ProcReply, ProcResult};
pub use status::{Error, STATUS_OK};
