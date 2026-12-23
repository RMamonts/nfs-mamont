//! Implements parsing for [`Nlm4TestArgs`] structure.

use std::io::Read;

use nfs_mamont_protocol::nlm::types::cookie::Cookie;
use nfs_mamont_protocol::nlm::types::procedures::test::Nlm4TestArgs;

use crate::parser::nlm::parse_lock;
use crate::parser::primitive::{bool, u64};
use crate::parser::Result;

/// Parses the arguments for an NLMv4 `TEST` operation from the provided `Read` source.
pub fn test(src: &mut impl Read) -> Result<Nlm4TestArgs> {
    Ok(Nlm4TestArgs {
        cookie: Cookie::new(u64(src)?),
        exclusive: bool(src)?,
        lock: parse_lock(src)?,
    })
}
