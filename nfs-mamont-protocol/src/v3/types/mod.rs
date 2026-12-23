//! On-wire result types of the NFSv3 procedures, as defined by RFC 1813.
//!
//! Each submodule pairs a [`Result`] of {success, fail} types used by the
//! corresponding vfs traits in `nfs-mamont`. The vfs modules re-export them, so
//! service implementations keep using the familiar paths.

pub mod access;
pub mod commit;
pub mod create;
pub mod dir_op;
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
