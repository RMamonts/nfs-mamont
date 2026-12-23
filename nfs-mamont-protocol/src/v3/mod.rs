//! NFS version 3 program wire data, as defined by RFC 1813.
//!
//! [`consts`] carries protocol constants (e.g. `NFS3_FHSIZE`), [`types`]
//! carries the argument/result structures of the NFSv3 procedures. The vfs
//! modules in `nfs-mamont` re-export the result types, so service
//! implementations keep using the familiar paths.

pub mod consts;
pub mod types;
