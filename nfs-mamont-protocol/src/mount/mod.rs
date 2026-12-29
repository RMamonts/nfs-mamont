//! MOUNT protocol (version 3) wire types, as specified in RFC 1813 section 5.0.
//!
//! <https://datatracker.ietf.org/doc/html/rfc1813#section-5.0>
//!
//! The module layout mirrors the protocol program: [`consts`] carries the
//! wire limits, [`types`] carries procedure arguments, results ([`types::mnt`],
//! [`types::umnt`], [`types::dump`], [`types::export`]) and the shared list
//! entries ([`types::MountEntry`], [`types::ExportEntry`], [`types::HostName`]).
//! The service traits live in the `nfs-mamont` crate's `mount` module
//! and consume these types directly.

pub mod consts;
pub mod types;
