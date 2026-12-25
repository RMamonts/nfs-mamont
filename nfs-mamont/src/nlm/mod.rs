//! Defines NLMv4 Network Lock Manager interface.
//!
//! This module contains the service trait and result wrapper for NLMv4
//! as defined in RFC 1813. The wire types live in [`nfs_mamont_protocol::nlm`]
//! and are consumed by the trait methods directly.

use nfs_mamont_protocol::nlm::types::procedures::{
    cancel::{Nlm4CancelArgs, Nlm4CancelRes},
    lock::{Nlm4LockArgs, Nlm4LockRes},
    test::{Nlm4TestArgs, Nlm4TestRes},
    unlock::{Nlm4UnlockArgs, Nlm4UnlockRes},
};

use crate::rpc::auth::Credential;

/// Wrapper for all supported NLMv4 procedure result types.
pub enum NlmRes {
    /// NLM NULL procedure — no data.
    Null,
    /// NLM LOCK procedure response.
    Lock(Nlm4LockRes),
    /// NLM UNLOCK procedure response.
    Unlock(Nlm4UnlockRes),
    /// NLM TEST procedure response.
    Test(Box<Nlm4TestRes>),
    /// NLM CANCEL procedure response.
    Cancel(Nlm4CancelRes),
}

/// Service trait for the complete NLM v4 protocol.
///
/// A type implementing [`Nlm`] must provide all four lock-management
/// operations defined by the NLM v4 protocol.
#[trait_variant::make(Send)]
pub trait Nlm {
    /// Acquires a lock.
    async fn lock(&self, args: Nlm4LockArgs, cred: &Credential) -> Nlm4LockRes;

    /// Releases a lock.
    async fn unlock(&self, args: Nlm4UnlockArgs, cred: &Credential) -> Nlm4UnlockRes;

    /// Tests whether a lock could be granted.
    async fn test(&self, args: Nlm4TestArgs, cred: &Credential) -> Nlm4TestRes;

    /// Cancels a pending lock request.
    async fn cancel(&self, args: Nlm4CancelArgs, cred: &Credential) -> Nlm4CancelRes;
}
