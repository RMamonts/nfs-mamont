//! NLMv4 lock owner identifier for `lock_manager`.

use crate::connection_id::ClientId;
use crate::nlm::{Name, OpaqueHandle};

/// Identifies a lock owner in the NLMv4 protocol.
///
/// Combines the server-side [`ClientId`] (stable across TCP reconnects and `nconnect`)
/// with the client-supplied `(caller_name, opaque_handle, system_identifier)` tuple.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NlmOwner {
    /// Opaque identifier of the client host.
    pub client_id: ClientId,
    /// Name of the client host holding or requesting the lock.
    pub caller_name: Name,
    /// Client-supplied opaque owner handle.
    pub opaque_handle: OpaqueHandle,
    /// Process identifier (PID) on the client host.
    pub system_identifier: i32,
}
