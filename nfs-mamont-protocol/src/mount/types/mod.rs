//! MOUNT protocol (version 3) procedure types, as specified in RFC 1813
//! section 5.0.
//!
//! Each submodule pairs the argument and result types of the corresponding
//! MOUNT procedure: [`mnt`] (MNT/UMNT pair), [`umnt`], [`dump`], [`export`].
//! The shared list entries ([`MountEntry`], [`ExportEntry`], [`HostName`])
//! live next to the procedures.

pub mod dump;
pub mod export;
pub mod mnt;
pub mod umnt;

use std::io;

use crate::file;
use crate::mount::consts::MOUNT_HOST_NAME_LEN;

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
