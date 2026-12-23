//! NFSv3-specific XDR serializers.
//!
//! Each submodule corresponds to an NFSv3 procedure and provides helpers that
//! serialize the associated `nfs_mamont_protocol::v3::types::*` result types into XDR.

pub mod access;
pub mod commit;
pub mod create;
pub mod fs_info;
pub mod fs_stat;
pub mod get_attr;
pub mod link;
pub mod lookup;
pub mod mk_dir;
pub mod mk_node;
pub mod path_conf;
pub mod read;
pub mod read_dir;
pub mod read_dir_plus;
pub mod read_link;
pub mod remove;
pub mod rename;
pub mod rm_dir;
pub mod set_attr;
pub mod symlink;
pub mod write;

use std::io::{Result, Write};

use nfs_mamont_protocol as protocol;

use super::super::variant;

/// Serializes `protocol::Error` as the XDR `nfsstat3` enum discriminant.
pub fn status(dest: &mut impl Write, stat: protocol::Error) -> Result<()> {
    variant(dest, stat)
}
