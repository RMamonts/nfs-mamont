//! XDR serializers for the NFSv3 `READLINK` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::read_link;

use crate::serializer::files::{file_attr, file_path};
use crate::serializer::option;

/// Serializes [`read_link::Success`] (READLINK3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: read_link::Success) -> io::Result<()> {
    option(dest, arg.symlink_attr, |attr, dest| file_attr(dest, &attr))?;
    file_path(dest, arg.data)
}

/// Serializes [`read_link::Fail`] (READLINK3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: read_link::Fail) -> io::Result<()> {
    option(dest, arg.symlink_attr, |attr, dest| file_attr(dest, &attr))
}
