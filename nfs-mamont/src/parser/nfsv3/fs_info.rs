//! Implements parsing for [`fs_info::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::fs_info;

use crate::parser::nfsv3::file;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `FSINFO` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<fs_info::Args> {
    Ok(fs_info::Args { root: file::handle(src)? })
}
