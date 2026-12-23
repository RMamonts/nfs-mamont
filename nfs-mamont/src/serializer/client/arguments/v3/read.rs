use std::io::{Result, Write};

use nfs_mamont_protocol::v3::types::read::Args;

use crate::serializer::files::file_handle;
use crate::serializer::{u32, u64};

/// Serializes the arguments [`Args`] for an NFSv3 `READ` operation to the provided `Write` destination.
pub fn read_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    file_handle(dest, arg.file)
        .and_then(|_| u64(dest, arg.offset))
        .and_then(|_| u32(dest, arg.count))
}
