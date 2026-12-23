//! NLMv4 UNLOCK procedure wire types.
//!
//! Argument and result structures for the `NLMPROC4_UNLOCK`
//! operation as specified in RFC 1813.

use crate::nlm::types::cookie::Cookie;
use crate::nlm::types::lock::Nlm4Lock;
use crate::nlm::types::Nlm4Stats;

/// Defines the information needed to remove a previously established lock.
pub struct Nlm4UnlockArgs {
    /// Transaction identifier for matching request/response.
    pub cookie: Cookie,
    /// Lock details (caller name, file handle, offset, length).
    pub lock: Nlm4Lock,
}

/// NLM UNLOCK result.
///
/// Returned by the [`NlmProc::Unlock`](crate::nlm::consts::NlmProc::Unlock) procedure.
pub struct Nlm4UnlockRes {
    /// Transaction identifier for matching request/response.
    pub cookie: Cookie,
    /// Status code (Granted, Denied, etc.).
    pub stat: Nlm4Stats,
}
