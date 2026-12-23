//! Implements parsing for [`fs_stat::Args`] structure.

use std::io::Read;

use crate::parser::nfsv3::file;
use crate::parser::Result;
use nfs_mamont_protocol::v3::fs_stat;

/// Parses the arguments for an NFSv3 `FSSTAT` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<fs_stat::Args> {
    Ok(fs_stat::Args { root: file::handle(src)? })
}
