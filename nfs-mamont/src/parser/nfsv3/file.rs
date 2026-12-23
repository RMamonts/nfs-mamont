//! Implements [`nfs_mamont_protocol::file`] structures parsing

use std::io::Read;

use nfs_mamont_protocol as protocol;
use nfs_mamont_protocol::consts::nfsv3::NFS3_FHSIZE;
use nfs_mamont_protocol::file::{Name, Path};
use nfs_mamont_protocol::{file, Attr, Device, Time, Type, WccAttr, MAX_PATH_LEN};

use crate::parser::primitive::{array, string_max_size, u32, u32_as_usize, u64, variant};
use crate::parser::{Error, Result};

/// Parses a [`file::Handle`] from the provided `Read` source.
pub fn handle(src: &mut impl Read) -> Result<file::Handle> {
    if u32_as_usize(src)? != NFS3_FHSIZE {
        return Err(Error::BadFileHandle);
    }
    let array = array::<{ NFS3_FHSIZE }>(src)?;
    Ok(file::Handle::from_bytes(array))
}

/// Parses a [`Type`] from the provided `Read` source.
pub fn r#type(src: &mut impl Read) -> Result<Type> {
    variant::<Type>(src)
}

/// Parses a [`Attr`] structure from the provided `Read` source.
#[allow(dead_code)]
pub fn attr(src: &mut impl Read) -> Result<Attr> {
    Ok(Attr {
        file_type: r#type(src)?,
        mode: u32(src)?,
        nlink: u32(src)?,
        uid: u32(src)?,
        gid: u32(src)?,
        size: u64(src)?,
        used: u64(src)?,
        device: device(src)?,
        fs_id: u64(src)?,
        file_id: u64(src)?,
        atime: time(src)?,
        mtime: time(src)?,
        ctime: time(src)?,
    })
}

/// Parses a [`Time`] structure from the provided `Read` source.
pub fn time(src: &mut impl Read) -> Result<Time> {
    Ok(Time { seconds: u32(src)?, nanos: u32(src)? })
}

/// Parses a [`Device`] structure from the provided `Read` source.
pub fn device(src: &mut impl Read) -> Result<Device> {
    Ok(Device { major: u32(src)?, minor: u32(src)? })
}

/// Parses a [`WccAttr`] structure from the provided `Read` source.
#[allow(dead_code)]
pub fn wcc_attr(src: &mut impl Read) -> Result<WccAttr> {
    Ok(WccAttr { size: u64(src)?, mtime: time(src)?, ctime: time(src)? })
}

/// Parses a [`file::Name`] structure from the provided `Read` source.
pub fn file_name(src: &mut impl Read) -> Result<file::Name> {
    Name::new(string_max_size(src, protocol::MAX_NAME_LEN)?).map_err(|_| Error::FormatMismatch)
}

/// Parses a [`file::Path`] structure from the provided `Read` source.
pub fn file_path(src: &mut impl Read) -> Result<file::Path> {
    Path::new(string_max_size(src, MAX_PATH_LEN)?).map_err(|_| Error::FormatMismatch)
}
