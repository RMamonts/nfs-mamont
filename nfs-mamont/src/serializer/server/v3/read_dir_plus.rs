//! XDR serializers for the NFSv3 `READDIRPLUS` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::read_dir_plus;
use nfs_mamont_protocol::v3::types::read_dir_plus::Entry;

use crate::serializer::files::{file_attr, file_handle, file_name};
use crate::serializer::{array, bool, option, u64};

/// Serializes a single [`Entry`] (READDIRPLUS3 entry) into XDR.
fn entry(dest: &mut impl Write, entry: Entry) -> io::Result<()> {
    u64(dest, entry.file_id)?;
    file_name(dest, entry.file_name)?;
    u64(dest, entry.cookie.raw())?;
    option(dest, entry.file_attr, |attr, dest| file_attr(dest, &attr))?;
    option(dest, entry.file_handle, |handle, dest| file_handle(dest, handle))
}

/// Serializes a list of [`Entry`] (linked list) into XDR.
fn dir_list_plus(dest: &mut impl Write, list: Vec<Entry>) -> io::Result<()> {
    for e in list {
        bool(dest, true)?;
        entry(dest, e)?;
    }
    bool(dest, false)
}

/// Serializes [`read_dir_plus::Success`] (READDIRPLUS3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: read_dir_plus::Success) -> io::Result<()> {
    option(dest, arg.dir_attr, |attr, dest| file_attr(dest, &attr))?;
    array(dest, arg.cookie_verifier.raw())?;
    dir_list_plus(dest, arg.entries)?;
    bool(dest, arg.eof)
}

/// Serializes [`read_dir_plus::Fail`] (READDIRPLUS3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: read_dir_plus::Fail) -> io::Result<()> {
    option(dest, arg.dir_attr, |attr, dest| file_attr(dest, &attr))
}
