//! Implements parsing for [`Nlm4UnlockArgs`] structure.

use std::io::Read;

use nfs_mamont_protocol::nlm::cookie::Cookie;
use nfs_mamont_protocol::nlm::procedures::unlock::Nlm4UnlockArgs;

use crate::parser::nlm::parse_lock;
use crate::parser::primitive::u64;
use crate::parser::Result;

/// Parses the arguments for an NLMv4 `UNLOCK` operation from the provided `Read` source.
pub fn unlock(src: &mut impl Read) -> Result<Nlm4UnlockArgs> {
    Ok(Nlm4UnlockArgs { cookie: Cookie::new(u64(src)?), lock: parse_lock(src)? })
}
