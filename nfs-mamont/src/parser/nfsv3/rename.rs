//! Implements parsing for [`rename::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::{dir_op, rename};

use crate::parser::nfsv3::file;
use crate::parser::nfsv3::file::file_name;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `RENAME` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<rename::Args> {
    Ok(rename::Args {
        from: dir_op::DirOpArgs { dir: file::handle(src)?, name: file_name(src)? },
        to: dir_op::DirOpArgs { dir: file::handle(src)?, name: file_name(src)? },
    })
}
