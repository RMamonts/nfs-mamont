//! Implements parsing for [`commit::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::commit;

use crate::parser::nfsv3::file;
use crate::parser::primitive::{u32, u64};
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `COMMIT` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<commit::Args> {
    Ok(commit::Args { file: file::handle(src)?, offset: u64(src)?, count: u32(src)? })
}
