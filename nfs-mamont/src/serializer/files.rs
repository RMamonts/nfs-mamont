//! Shared XDR serializers for common NFSv3 data structures.

use std::io;
use std::io::{ErrorKind, Write};

use nfs_mamont_protocol as protocol;
use nfs_mamont_protocol::file::{Handle, Name, Path};
use nfs_mamont_protocol::v3::consts::NFS3_FHSIZE;
use nfs_mamont_protocol::v3::types::dir_op::DirOpArgs;
use nfs_mamont_protocol::{Attr, Time, Type, WccAttr, MAX_PATH_LEN};

use crate::serializer::{array, option, string_max_size, u32, u64, usize_as_u32, variant};

/// Serializes [`Time`] into XDR `nfstime3`.
pub fn nfs_time(dest: &mut impl Write, arg: Time) -> io::Result<()> {
    u32(dest, arg.seconds).and_then(|_| u32(dest, arg.nanos))
}

/// Serializes [`Handle`] into XDR `nfs_fh3`.
pub fn file_handle(dest: &mut impl Write, fh: Handle) -> io::Result<()> {
    usize_as_u32(dest, NFS3_FHSIZE).and_then(|_| array(dest, fh.into_bytes()))
}

/// Serializes [Type] as the XDR `ftype3` enum discriminant.
pub fn file_type(dest: &mut impl Write, file_type: Type) -> io::Result<()> {
    variant::<Type>(dest, file_type)
}

/// Serializes [`Attr`] as XDR `fattr3` (file attributes).
pub fn file_attr(dest: &mut impl Write, attr: &Attr) -> io::Result<()> {
    file_type(dest, attr.file_type)?;
    u32(dest, attr.mode)?;
    u32(dest, attr.nlink)?;
    u32(dest, attr.uid)?;
    u32(dest, attr.gid)?;
    u64(dest, attr.size)?;
    u64(dest, attr.used)?;
    u32(dest, attr.device.major)?;
    u32(dest, attr.device.minor)?;
    u64(dest, attr.fs_id)?;
    u64(dest, attr.file_id)?;
    nfs_time(dest, attr.atime)?;
    nfs_time(dest, attr.mtime)?;
    nfs_time(dest, attr.ctime)
}

/// Serializes [`WccAttr`] as XDR `wcc_attr` (weak cache consistency).
pub fn wcc_attr(dest: &mut impl Write, wcc: WccAttr) -> io::Result<()> {
    u64(dest, wcc.size)?;
    nfs_time(dest, wcc.mtime)?;
    nfs_time(dest, wcc.ctime)
}

/// Serializes [`protocol::WccData`] as XDR `wcc_data` (before/after attributes).
pub fn wcc_data(dest: &mut impl Write, wcc: protocol::WccData) -> io::Result<()> {
    option(dest, wcc.before, |attr, dest| wcc_attr(dest, attr))?;
    option(dest, wcc.after, |attr, dest| file_attr(dest, &attr))
}

/// Serializes [`Name`] as XDR `filename3` (bounded string).
pub fn file_name(dest: &mut impl Write, file_name: Name) -> io::Result<()> {
    string_max_size(dest, file_name.as_str(), protocol::MAX_NAME_LEN)
}

/// Serializes [`Path`] as XDR `path` (bounded string).
pub fn file_path(dest: &mut impl Write, file_name: Path) -> io::Result<()> {
    let path = file_name
        .into_inner()
        .into_os_string()
        .into_string()
        .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "invalid path"))?;
    string_max_size(dest, &path, MAX_PATH_LEN)
}

/// Serializes [`DirOpArgs`] as XDR `diroparg3`.
#[allow(dead_code)]
pub fn dir_op_arg(dest: &mut impl Write, arg: DirOpArgs) -> io::Result<()> {
    file_handle(dest, arg.dir).and_then(|_| file_name(dest, arg.name))
}
