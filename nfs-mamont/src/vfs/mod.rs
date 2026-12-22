//! Defines NFSv3 Virtual File System interface --- [`Vfs`].

use crate::protocol::Buffer;

pub mod access;
pub mod commit;
pub mod create;
pub mod file;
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

#[cfg(test)]
mod tests;

/// Maximum length of name passed into [`Vfs`] methods.
pub const MAX_NAME_LEN: usize = 255;

/// Maximum length of file path passed into [`Vfs`] methods.
pub const MAX_PATH_LEN: usize = 1024;

/// On-wire NFSv3 data model: `nfsstat3` status codes and `fattr3` attributes.
pub use crate::protocol::{Error, WccData, STATUS_OK};

/// This struct represents the generic `diropargs3` structure from NFSv3.
///
/// It is used by several directory operations (for example, create, mkdir, rmdir,
/// remove, symlink, mknod, link, and rename). See NFSv3 RFC 1813:
/// <https://datatracker.ietf.org/doc/html/rfc1813#autoid-15>
pub struct DirOpArgs {
    /// The file handle for the directory.
    pub dir: file::Handle,
    /// The name of the entry within the directory.
    pub name: file::Name,
}

pub trait Vfs<B: Buffer>:
    get_attr::GetAttr
    + set_attr::SetAttr
    + lookup::Lookup
    + access::Access
    + read_link::ReadLink
    + read::Read<B>
    + write::Write<B>
    + create::Create
    + mk_dir::MkDir
    + symlink::Symlink
    + mk_node::MkNode
    + remove::Remove
    + rm_dir::RmDir
    + rename::Rename
    + link::Link
    + read_dir::ReadDir
    + read_dir_plus::ReadDirPlus
    + fs_stat::FsStat
    + fs_info::FsInfo
    + path_conf::PathConf
    + commit::Commit
{
}

impl<T, B> Vfs<B> for T
where
    B: Buffer,
    T: get_attr::GetAttr
        + set_attr::SetAttr
        + lookup::Lookup
        + access::Access
        + read_link::ReadLink
        + read::Read<B>
        + write::Write<B>
        + create::Create
        + mk_dir::MkDir
        + symlink::Symlink
        + mk_node::MkNode
        + remove::Remove
        + rm_dir::RmDir
        + rename::Rename
        + link::Link
        + read_dir::ReadDir
        + read_dir_plus::ReadDirPlus
        + fs_stat::FsStat
        + fs_info::FsInfo
        + path_conf::PathConf
        + commit::Commit,
{
}

/// Wrapper for all supported NFSv3 procedure result types coming from [`Vfs`].
pub enum NfsRes<B: Buffer> {
    Null,
    GetAttr(std::result::Result<get_attr::Success, get_attr::Fail>),
    SetAttr(std::result::Result<set_attr::Success, set_attr::Fail>),
    LookUp(std::result::Result<lookup::Success, lookup::Fail>),
    Access(std::result::Result<access::Success, access::Fail>),
    ReadLink(std::result::Result<read_link::Success, read_link::Fail>),
    Read(std::result::Result<read::Success<B>, read::Fail>),
    Write(std::result::Result<write::Success, write::Fail>),
    Create(std::result::Result<create::Success, create::Fail>),
    MkDir(std::result::Result<mk_dir::Success, mk_dir::Fail>),
    SymLink(std::result::Result<symlink::Success, symlink::Fail>),
    MkNod(std::result::Result<mk_node::Success, mk_node::Fail>),
    Remove(std::result::Result<remove::Success, remove::Fail>),
    RmDir(std::result::Result<rm_dir::Success, rm_dir::Fail>),
    Rename(std::result::Result<rename::Success, rename::Fail>),
    Link(std::result::Result<link::Success, link::Fail>),
    ReadDir(std::result::Result<read_dir::Success, read_dir::Fail>),
    ReadDirPlus(std::result::Result<read_dir_plus::Success, read_dir_plus::Fail>),
    FsStat(std::result::Result<fs_stat::Success, fs_stat::Fail>),
    FsInfo(std::result::Result<fs_info::Success, fs_info::Fail>),
    PathConf(std::result::Result<path_conf::Success, path_conf::Fail>),
    Commit(std::result::Result<commit::Success, commit::Fail>),
}

impl<B: Buffer> NfsRes<B> {
    /// Returns the domain error when the NFS result variant is `Err`, if present.
    pub fn error_from_response(&self) -> Option<Error> {
        match self {
            NfsRes::Null => None,
            NfsRes::GetAttr(Err(err)) => Some(err.error),
            NfsRes::SetAttr(Err(err)) => Some(err.error),
            NfsRes::LookUp(Err(err)) => Some(err.error),
            NfsRes::Access(Err(err)) => Some(err.error),
            NfsRes::ReadLink(Err(err)) => Some(err.error),
            NfsRes::Read(Err(err)) => Some(err.error),
            NfsRes::Write(Err(err)) => Some(err.error),
            NfsRes::Create(Err(err)) => Some(err.error),
            NfsRes::MkDir(Err(err)) => Some(err.error),
            NfsRes::SymLink(Err(err)) => Some(err.error),
            NfsRes::MkNod(Err(err)) => Some(err.error),
            NfsRes::Remove(Err(err)) => Some(err.error),
            NfsRes::RmDir(Err(err)) => Some(err.error),
            NfsRes::Rename(Err(err)) => Some(err.error),
            NfsRes::Link(Err(err)) => Some(err.error),
            NfsRes::ReadDir(Err(err)) => Some(err.error),
            NfsRes::ReadDirPlus(Err(err)) => Some(err.error),
            NfsRes::FsStat(Err(err)) => Some(err.error),
            NfsRes::FsInfo(Err(err)) => Some(err.error),
            NfsRes::PathConf(Err(err)) => Some(err.error),
            NfsRes::Commit(Err(err)) => Some(err.error),
            _ => None,
        }
    }
}
