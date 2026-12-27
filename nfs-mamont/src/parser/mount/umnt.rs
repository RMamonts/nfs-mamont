use std::io::Read;

use nfs_mamont_protocol::file;
use nfs_mamont_protocol::mount::consts::MOUNT_DIRPATH_LEN;
use nfs_mamont_protocol::mount::types::umnt::Args;

use crate::parser::primitive::string_max_size;
use crate::parser::Error;
use crate::parser::Result;

/// Parses the arguments for an Unmount operation.
pub fn unmount(src: &mut impl Read) -> Result<Args> {
    let path = string_max_size(src, MOUNT_DIRPATH_LEN)?;
    Ok(Args { dirpath: file::Path::new(path).map_err(|_| Error::FormatMismatch)? })
}
