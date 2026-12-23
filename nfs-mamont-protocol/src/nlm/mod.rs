//! NLMv4 (Network Lock Manager, version 4) wire types.
//!
//! The module layout mirrors the protocol program: [`consts`] carries the
//! wire limits and procedure numbers, [`types`] carries the status codes
//! ([`types::Nlm4Stats`]), the opaque lock owner handle ([`types::OpaqueHandle`]),
//! the caller name ([`types::Name`]) and the procedure argument/result
//! structures ([`types::procedures`]). The service traits live in the
//! `nfs-mamont` crate's `nlm` module and consume these types directly.

pub mod consts;
pub mod types;
