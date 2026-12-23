use std::io::{Result, Write};

use crate::serializer;
use crate::serializer::files::file_handle;
use nfs_mamont_protocol::v3::access::Args;

/// Serializes the arguments [`Args`] for an NFSv3 `ACCESS` operation to the provided `Write` destination.
pub fn access_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    file_handle(dest, arg.file).and_then(|_| serializer::u32(dest, arg.mask.bits()))
}
