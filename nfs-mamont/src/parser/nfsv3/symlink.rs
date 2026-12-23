//! Implements parsing for [`symlink::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::symlink;

use crate::parser::nfsv3::file;
use crate::parser::nfsv3::file::{file_name, file_path};
use crate::parser::nfsv3::set_attr::new_attr;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `SYMLINK` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<symlink::Args> {
    Ok(symlink::Args {
        object: nfs_mamont_protocol::v3::types::dir_op::DirOpArgs {
            dir: file::handle(src)?,
            name: file_name(src)?,
        },
        attr: new_attr(src)?,
        path: file_path(src)?,
    })
}
