use std::io;
use std::io::{Result, Write};

use nfs_mamont_protocol::v3::types::write::Args;
use nfs_mamont_protocol::Buffer;

use crate::serializer::files::file_handle;
use crate::serializer::{padding, u32, u64, usize_as_u32, variant};

/// Serializes buffer data.
///
/// ## Warning:
/// should be used only in tests
pub fn slice(dest: &mut impl Write, arg: impl Buffer) -> Result<()> {
    let size: usize = arg.chunks().map(|buf| buf.len()).sum();
    usize_as_u32(dest, size)?;
    for buf in arg.chunks() {
        dest.write_all(buf)?;
    }
    padding(dest, size)?;
    Ok(())
}

/// Serializes the arguments [`Args`] for an NFSv3 `WRITE` operation to the provided `Write` destination.
pub fn write_args(dest: &mut impl Write, arg: Args<impl Buffer>) -> Result<()> {
    let size = arg.data.chunks().map(|buf| buf.len()).sum::<usize>();
    if size != arg.size as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "size of Buffer does not equal size",
        ));
    }
    file_handle(dest, arg.file)
        .and_then(|_| u64(dest, arg.offset))
        .and_then(|_| u32(dest, arg.size))
        .and_then(|_| variant(dest, arg.stable))
        .and_then(|_| slice(dest, arg.data))
}
