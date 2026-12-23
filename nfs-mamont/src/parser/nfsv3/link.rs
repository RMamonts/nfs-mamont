//! Implements parsing for [`link::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::link;

use crate::parser::nfsv3::file;
use crate::parser::nfsv3::file::file_name;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `LINK` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<link::Args> {
    Ok(link::Args {
        file: file::handle(src)?,
        link: nfs_mamont_protocol::v3::types::dir_op::DirOpArgs {
            dir: file::handle(src)?,
            name: file_name(src)?,
        },
    })
}
