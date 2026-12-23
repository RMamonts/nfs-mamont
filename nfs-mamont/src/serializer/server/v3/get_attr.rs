//! XDR serializers for the NFSv3 `GETATTR` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::get_attr;

use crate::serializer::files::file_attr;

/// Serializes [`get_attr::Success`] (GETATTR3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: get_attr::Success) -> io::Result<()> {
    file_attr(dest, &arg.object)
}

/// Serializes [`get_attr::Fail`] (GETATTR3resfail body) into XDR.
pub fn result_fail(_dest: &mut impl Write, _arg: get_attr::Fail) -> io::Result<()> {
    Ok(())
}
