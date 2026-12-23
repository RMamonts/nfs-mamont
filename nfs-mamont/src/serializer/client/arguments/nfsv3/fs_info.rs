use std::io::{Result, Write};

use crate::serializer::files::file_handle;
use nfs_mamont_protocol::v3::fs_info::Args;

/// Serializes the arguments [`Args`] for an NFSv3 `FSINFO` operation to the provided `Write` destination.
pub fn fs_info_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    file_handle(dest, arg.root)
}
