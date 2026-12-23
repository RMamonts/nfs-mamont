//! MOUNT protocol (version 3) wire types, as specified in RFC 1813 section 5.0.
//!
//! <https://datatracker.ietf.org/doc/html/rfc1813#section-5.0>
//!
//! Carries the on-wire data model of the MOUNT program: the `mountstat3`
//! error codes ([`mnt::Fail`]), procedure arguments and results ([`mnt::Args`],
//! [`mnt::Success`], [`umnt::Args`], [`dump::Success`], [`export::Success`])
//! and the shared list entries ([`MountEntry`], [`ExportEntry`], [`HostName`]).
//! The service traits live in the `nfs-mamont` crate's `mount` module
//! and consume these types directly.

pub mod dump;
pub mod export;
pub mod mnt;
pub mod umnt;

use std::io;

use crate::consts::mount::MOUNT_HOST_NAME_LEN;
use crate::file;

/// Client host name.
#[derive(Clone, Debug, PartialEq, Hash, Eq)]
pub struct HostName(String);

impl HostName {
    pub fn new(name: String) -> io::Result<Self> {
        if name.len() > MOUNT_HOST_NAME_LEN {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "host name too long"));
        }
        Ok(HostName(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Entry of the list maintained on the server of clients
/// that have requested file handles with the MNT procedure.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MountEntry {
    /// Name of the client host that is sending RPC.
    pub hostname: HostName,
    /// Server pathname of a directory.
    pub directory: file::Path,
}

/// Export entry, containing list of clients, allowed to
/// mount the specified directory.
#[derive(Clone)]
pub struct ExportEntry {
    /// Exported directory.
    pub directory: file::Path,
    /// Client host names. They are implementation specific
    /// and cannot be directly interpreted by clients.
    pub names: Vec<HostName>,
}
