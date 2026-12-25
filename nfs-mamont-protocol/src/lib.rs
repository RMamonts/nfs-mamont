//! On-wire data model of the protocols spoken by the nfs-mamont server.
//!
//! This crate carries the wire types of the three RPC programs served by
//! `nfs-mamont`. Each program is organized as its own module tree:
//! - NFS version 3: [`v3`] with protocol constants ([`v3::consts`])
//!   and procedure argument/result structures ([`v3::types`]);
//! - NFS version 4: [`v4`] with protocol constants ([`v4::consts`]),
//!   shared handle/state types ([`v4::file`]) and per-operation
//!   argument/result structures ([`v4::access`], [`v4::open`], ...);
//! - MOUNT version 3: [`mount`] with [`mount::consts`] and
//!   [`mount::types`] procedure structures;
//! - NLM version 4: [`nlm`] with [`nlm::consts`] and [`nlm::types`]
//!   lock types, cookies and procedure structures.
//!
//! Shared wire types used across programs stay at the top level:
//! [`mod@file`] handles and paths, [`Attr`] node attributes and
//! [`STATUS_OK`]/[`Error`] codes.
//!
//! [`Buffer`] is the byte buffer contract the codec operates on, and
//! [`rpc`] carries the RPC-level authentication flavors.
//!
//! The service traits and the server itself live in the `nfs-mamont` crate;
//! this crate only names the data that travels on the wire. The codec, the
//! dispatcher and the vfs layer consume these types directly.

mod attr;
mod buffer;
pub mod file;
pub mod mount;
pub mod nlm;
pub mod rpc;
mod status;
pub mod v3;
pub mod v4;

#[cfg(test)]
mod tests;

pub use attr::{Attr, Device, Time, Type, WccAttr, WccData};
pub use buffer::Buffer;
pub use file::{BackendId, Handle, Name, Path, PAYLOAD_SIZE};
pub use status::{Error, STATUS_OK};

/// Maximum length of name in NFSv3 path components.
pub const MAX_NAME_LEN: usize = 255;

/// Maximum length of file path in NFSv3 requests.
pub const MAX_PATH_LEN: usize = 1024;
