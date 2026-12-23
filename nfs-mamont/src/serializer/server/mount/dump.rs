use std::io;
use std::io::Write;

use nfs_mamont_protocol::mount::consts::MOUNT_HOST_NAME_LEN;
use nfs_mamont_protocol::mount::types;
use nfs_mamont_protocol::mount::types::dump;

use crate::serializer::files::file_path;
use crate::serializer::{bool, string_max_size};

/// Serializes [`types::MountEntry`] as an XDR `mountbody` linked list node.
pub fn mount_entry(dest: &mut impl Write, arg: types::MountEntry) -> io::Result<()> {
    string_max_size(dest, arg.hostname.as_str(), MOUNT_HOST_NAME_LEN)?;
    file_path(dest, arg.directory)
}

/// Serializes [`dump::Success`] as an XDR `mountbody` linked list node.
pub fn result_ok(dest: &mut impl Write, arg: dump::Success) -> io::Result<()> {
    for item in arg.mount_list {
        bool(dest, true)?;
        mount_entry(dest, item)?;
    }
    bool(dest, false)
}
