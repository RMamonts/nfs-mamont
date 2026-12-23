//! XDR serializers for the NFSv3 `FSINFO` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::fs_info;

use crate::serializer::files::{file_attr, nfs_time};
use crate::serializer::{option, u32, u64};

/// Serializes [`fs_info::Success`] (FSINFO3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: fs_info::Success) -> io::Result<()> {
    option(dest, arg.root_attr, |attr, dest| file_attr(dest, &attr))?;
    u32(dest, arg.read_max)?;
    u32(dest, arg.read_pref)?;
    u32(dest, arg.read_mult)?;
    u32(dest, arg.write_max)?;
    u32(dest, arg.write_pref)?;
    u32(dest, arg.write_mult)?;
    u32(dest, arg.read_dir_pref)?;
    u64(dest, arg.max_file_size)?;
    nfs_time(dest, arg.time_delta)?;
    u32(dest, arg.properties.bits())
}

/// Serializes [`fs_info::Fail`] (FSINFO3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: fs_info::Fail) -> io::Result<()> {
    option(dest, arg.root_attr, |attr, dest| file_attr(dest, &attr))
}
