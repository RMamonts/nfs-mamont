//! XDR serializers for the NFSv3 `READDIR` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::read_dir;
use nfs_mamont_protocol::v3::types::read_dir::Entry;

use crate::serializer::files::{file_attr, file_name};
use crate::serializer::{array, bool, option, u64};

/// Serializes a single [`Entry`] (READDIR3 entry) into XDR.
fn entry(dest: &mut impl Write, entry: Entry) -> io::Result<()> {
    u64(dest, entry.file_id)?;
    file_name(dest, entry.file_name)?;
    u64(dest, entry.cookie.raw())
}

/// Serializes a list of [`Entry`] (linked list) into XDR.
fn dir_list(dest: &mut impl Write, list: Vec<Entry>) -> io::Result<()> {
    for e in list {
        bool(dest, true)?;
        entry(dest, e)?;
    }
    bool(dest, false)
}

/// Serializes [`read_dir::Success`] (READDIR3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: read_dir::Success) -> io::Result<()> {
    option(dest, arg.dir_attr, |attr, dest| file_attr(dest, &attr))?;
    array(dest, arg.cookie_verifier.raw())?;
    dir_list(dest, arg.entries)?;
    bool(dest, arg.eof)
}

/// Serializes [`read_dir::Fail`] (READDIR3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: read_dir::Fail) -> io::Result<()> {
    option(dest, arg.dir_attr, |attr, dest| file_attr(dest, &attr))
}
