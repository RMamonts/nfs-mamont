//! NLMv4 TEST procedure wire types.
//!
//! Argument and result structures for the `NLMPROC4_TEST`
//! operation as specified in RFC 1813.

use crate::nlm::types::cookie::Cookie;
use crate::nlm::types::holder::Nlm4Holder;
use crate::nlm::types::lock::Nlm4Lock;
use crate::nlm::types::Nlm4Stats;

/// NLM TEST arguments.
///
/// Used to test whether a lock can be granted without actually acquiring it.
pub struct Nlm4TestArgs {
    /// Transaction identifier for matching request/response.
    pub cookie: Cookie,
    /// `True` for exclusive lock, `false` for shared lock.
    pub exclusive: bool,
    /// Lock details (caller name, file handle, offset, length).
    pub lock: Nlm4Lock,
}

/// NLM TEST result.
///
/// Returned by the [`NlmProc::Test`](crate::nlm::consts::NlmProc::Test) procedure.
pub struct Nlm4TestRes {
    /// Transaction identifier for matching request/response.
    pub cookie: Cookie,
    /// Status with optional holder info (if denied).
    pub test_stat: Nlm4TestReply,
}

/// NLM TEST reply status union.
///
/// Contains either granted status (no holder), or denied with holder info.
pub struct Nlm4TestReply {
    /// Status code (Granted, Denied, etc.).
    pub stat: Nlm4Stats,
    /// Present only when stat is Denied — info about current lock holder.
    pub holder: Option<Nlm4Holder>,
}
