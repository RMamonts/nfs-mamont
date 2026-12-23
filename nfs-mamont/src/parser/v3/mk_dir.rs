//! Implements parsing for [`mk_dir::Args`] structure.

use std::io::Read;

use nfs_mamont_protocol::v3::types::{dir_op, mk_dir};

use crate::parser::v3::file;
use crate::parser::v3::file::file_name;
use crate::parser::v3::set_attr::new_attr;
use crate::parser::Result;

/// Parses the arguments for an NFSv3 `MKDIR` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<mk_dir::Args> {
    Ok(mk_dir::Args {
        object: dir_op::DirOpArgs { dir: file::handle(src)?, name: file_name(src)? },
        attr: new_attr(src)?,
    })
}
