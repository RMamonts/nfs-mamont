use std::io::{Result, Write};

use nfs_mamont_protocol::v3::types::remove::Args;

use crate::serializer::files::dir_op_arg;

/// Serializes the arguments [`Args`] for an NFSv3 `REMOVE` operation to the provided `Write` destination.
pub fn remove_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    dir_op_arg(dest, arg.object)
}
