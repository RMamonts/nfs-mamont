//! Implements parsing for [`path_conf::Args`] structure.

use std::io::Read;

use crate::parser::nfsv3::file;
use crate::parser::Result;
use nfs_mamont_protocol::v3::path_conf;

/// Parses the arguments for an NFSv3 `PATHCONF` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<path_conf::Args> {
    Ok(path_conf::Args { file: file::handle(src)? })
}
