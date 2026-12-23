//! XDR serializers for the NFSv3 `LINK` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::link;

use crate::serializer::files::{file_attr, wcc_data};
use crate::serializer::option;

/// Serializes [`link::Success`] (LINK3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: link::Success) -> io::Result<()> {
    option(dest, arg.file_attr, |attr, dest| file_attr(dest, &attr))?;
    wcc_data(dest, arg.dir_wcc)
}

/// Serializes [`link::Fail`] (LINK3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: link::Fail) -> io::Result<()> {
    option(dest, arg.file_attr, |attr, dest| file_attr(dest, &attr))?;
    wcc_data(dest, arg.dir_wcc)
}
