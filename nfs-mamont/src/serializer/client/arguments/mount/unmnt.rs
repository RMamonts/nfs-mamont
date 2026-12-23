use std::io;
use std::io::Write;

use crate::serializer::files::file_path;
use nfs_mamont_protocol::mount::umnt;

/// Serializes the arguments [`umnt::Args`] for a Mount `UNMOUNT` operation to the provided `Write` destination.
pub fn unmount_args(dest: &mut impl Write, arg: umnt::Args) -> io::Result<()> {
    file_path(dest, arg.dirpath)
}
