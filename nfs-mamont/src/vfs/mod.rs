//! NFS server virtual file system interface.
//!
//! The [`v3`] module defines the backend contract for NFSv3 and the [`v4`]
//! module the backend contract for NFSv4.
//! On-wire types live in [`nfs_mamont_protocol::v3::types`] and
//! [`nfs_mamont_protocol::v4`] respectively.

pub mod v3;
pub mod v4;
