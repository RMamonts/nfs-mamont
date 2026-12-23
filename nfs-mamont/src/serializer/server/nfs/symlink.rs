//! XDR serializers for the NFSv3 `SYMLINK` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::symlink;

use crate::serializer::files::{file_attr, file_handle, wcc_data};
use crate::serializer::option;

/// Serializes [`symlink::Success`] (SYMLINK3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: symlink::Success) -> io::Result<()> {
    option(dest, arg.file, |fh, dest| file_handle(dest, fh))?;
    option(dest, arg.attr, |attr, dest| file_attr(dest, &attr))?;
    wcc_data(dest, arg.wcc_data)
}

/// Serializes [`symlink::Fail`] (SYMLINK3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: symlink::Fail) -> io::Result<()> {
    wcc_data(dest, arg.dir_wcc)
}
