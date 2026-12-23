//! Implements parsing for [`mk_dir::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::mk_dir;

use crate::parser::nfsv3::file;
use crate::parser::nfsv3::file::file_name;
use crate::parser::nfsv3::set_attr::new_attr;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `MKDIR` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<mk_dir::Args> {
    Ok(mk_dir::Args {
        object: nfs_mamont_protocol::v3::types::dir_op::DirOpArgs {
            dir: file::handle(src)?,
            name: file_name(src)?,
        },
        attr: new_attr(src)?,
    })
}
