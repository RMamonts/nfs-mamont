//! NFS version 3 program wire data, as defined by RFC 1813.
//!
//! [`consts`] carries protocol constants (e.g. `NFS3_FHSIZE`), [`types`]
//! carries the argument/result structures of the NFSv3 procedures. The
//! service traits in `nfs-mamont` — `vfs::v3::Vfs`, `mount::Mount`,
//! `nlm::Nlm` — consume these structures directly, so service
//! implementations import the result types from this crate.

pub mod consts;
pub mod types;
