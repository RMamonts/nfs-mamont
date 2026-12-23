//! Parsing of NLMv4 procedure arguments from incoming RPC calls.

use std::io::Read;

use nfs_mamont_protocol::nlm::consts::OPAQUE_HANDLE_SIZE;
use nfs_mamont_protocol::nlm::consts::{self};
use nfs_mamont_protocol::nlm::types::lock::Nlm4Lock;
use nfs_mamont_protocol::nlm::types::{Name, OpaqueHandle};

use crate::parser::nfsv3::file;
use crate::parser::primitive::{i32, string_max_size, u64, vec_max_size};
use crate::parser::{Error, Result};

pub mod cancel;
pub mod lock;
pub mod test;
pub mod unlock;

/// Decodes the lock-owner identifier from an NLM request.
/// The wire encoding is a variable-length opaque capped at [`OPAQUE_HANDLE_SIZE`].
pub fn opaque_handle(src: &mut impl Read) -> Result<OpaqueHandle> {
    OpaqueHandle::new(vec_max_size(src, OPAQUE_HANDLE_SIZE)?).map_err(|_| Error::FormatMismatch)
}

pub fn caller_name(src: &mut impl Read) -> Result<Name> {
    Name::new(string_max_size(src, consts::LM_MAXSTRLEN)?).map_err(|_| Error::FormatMismatch)
}

/// Decodes the lock-arguments block shared by every LOCK/UNLOCK/TEST/CANCEL request.
pub fn parse_lock(src: &mut impl Read) -> Result<Nlm4Lock> {
    Ok(Nlm4Lock {
        caller_name: caller_name(src)?,
        file_handle: file::handle(src)?,
        opaque_handle: opaque_handle(src)?,
        system_identifier: i32(src)?,
        lock_offset: u64(src)?,
        lock_length: u64(src)?,
    })
}

#[cfg(test)]
mod tests;
