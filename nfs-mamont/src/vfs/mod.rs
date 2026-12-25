//! Defines NFSv3 Virtual File System interface --- [`Vfs`].

use num_derive::{FromPrimitive, ToPrimitive};

use crate::allocator::Buffer;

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

/// Represents `OK` variant in enum `nfsstat3`, that indicates of successful operation
pub const STATUS_OK: usize = 0;

/// [`Vfs`] errors.
#[repr(u32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, ToPrimitive, FromPrimitive)]
pub enum Error {
    /// Not owner. The operation was not allowed because the
    /// caller is either not a privileged user (root) or not the
    /// owner of the target of the operation.
    Permission = 1,
    // Assume NOENT.
    /// No such file or directory. The file or directory name
    /// specified does not exist.
    NoEntry = 2,
    /// I/O error. A hard error (for example, a disk error)
    /// occurred while processing the requested operation.
    IO = 5,
    /// I/O error. No such device or address.
    NXIO = 6,
    /// Permission denied. The caller does not have the correct
    /// permission to perform the requested operation. Contrast
    /// this with NFS3ERR_PERM, which restricts itself to owner
    /// or privileged user permission failures.
    Access = 13,
    /// File exists. The file specified already exists.
    Exist = 17,
    /// Attempt to do a cross-device hard link.
    XDev = 18,
    /// No such device.
    NoDev = 19,
    /// Not a directory. The caller specified a non-directory in
    /// a directory operation.
    NotDir = 20,
    /// Is a directory. The caller specified a directory in a
    /// non-directory operation.
    IsDir = 21,
    /// Invalid argument or unsupported argument for an
    /// operation. Two examples are attempting a [`read_link`] on an
    /// object other than a symbolic link or attempting to
    /// [`set_attr`] a time field on a server that does not support
    /// this operation.
    InvalidArgument = 22,
    /// File too large. The operation would have caused a file to
    /// grow beyond the server's limit.
    FileTooLarge = 27,
    /// No space left on device. The operation would have caused
    /// the server's file system to exceed its limit.
    NoSpace = 28,
    /// Read-only file system. A modifying operation was
    /// attempted on a read-only file system.
    ReadOnlyFs = 30,
    /// Too many hard links.
    TooManyLinks = 31,
    /// The filename in an operation was too long.
    NameTooLong = 63,
    /// An attempt was made to remove a directory that was not
    /// empty.
    NotEmpty = 66,
    /// Resource (quota) hard limit exceeded. The user's resource
    /// limit on the server has been exceeded.
    QuotaExceeded = 69,
    /// Invalid file handle. The file handle given in the
    /// arguments was invalid. The file referred to by that file
    /// handle no longer exists or access to it has been
    /// revoked.
    StaleFile = 70,
    /// Too many levels of remote in path. The file handle given
    /// in the arguments referred to a file on a non-local file
    /// system on the server.
    TooManyLevelsOfRemote = 71,
    /// Illegal NFS file handle. The file handle failed internal
    /// consistency checks.
    BadFileHandle = 10001,
    /// Update synchronization mismatch was detected during a
    /// [`set_attr`] operation.
    NotSync = 10002,
    /// [`read_dir`] or [`read_dir_plus`] cookie is stale.
    BadCookie = 10003,
    /// Operation is not supported.
    NotSupported = 10004,
    /// Buffer or request is too small.
    TooSmall = 10005,
    /// An error occurred on the server which does not map to any
    /// of the legal NFS version 3 protocol error values.  The
    /// client should translate this into an appropriate error.
    /// UNIX clients may choose to translate this to EIO.
    ServerFault = 10006,
    /// An attempt was made to create an object of a type not
    /// supported by the [`crate::vfs`] implementation.
    BadType = 10007,
    /// The server initiated the request, but was not able to
    /// complete it in a timely fashion. The client should wait
    /// and then try the request with a new RPC transaction ID.
    /// to process a file that has been migrated. In this case,
    /// the server should start the immigration process and
    /// respond to client with this error.
    JUKEBOX = 10008,
}

/// Weak cache consistency data (`wcc_data` in RFC 1813).
///
/// [`Default::default`] produces empty data (`before: None`, `after: None`),
/// used when no attributes are available.
#[derive(Clone, Default)]
pub struct WccData {
    /// Object attributes before the operation, if available.
    pub before: Option<file::WccAttr>,
    /// Object attributes after the operation, if available.
    pub after: Option<file::Attr>,
}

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

/// Generates `Fail::from_err` constructors for [`crate::vfs`] procedure modules.
///
/// Each entry names a submodule defining `pub struct Fail` with an `error: Error`
/// field and lists the remaining fields of `Fail` to fill with [`Default::default`].
macro_rules! impl_fail_from_err {
    ($($mod_name:ident { $($field:ident),* }),* $(,)?) => {
        $(
            impl $mod_name::Fail {
                /// Creates a `Fail` result from an [`Error`] with default values for all other fields.
                pub fn from_err(error: Error) -> Self {
                    Self {
                        error,
                        $($field: Default::default(),)*
                    }
                }
            }

            impl From<Error> for $mod_name::Fail {
                fn from(error: Error) -> Self {
                    Self::from_err(error)
                }
            }
        )*
    };
}

impl_fail_from_err!(
    access { object_attr },
    commit { file_wcc },
    create { wcc_data },
    fs_info { root_attr },
    fs_stat { root_attr },
    get_attr {},
    link { file_attr, dir_wcc },
    lookup { dir_attr },
    mk_dir { dir_wcc },
    mk_node { dir_wcc },
    path_conf { file_attr },
    read { file_attr },
    read_dir { dir_attr },
    read_dir_plus { dir_attr },
    read_link { symlink_attr },
    remove { dir_wcc },
    rename { from_dir_wcc, to_dir_wcc },
    rm_dir { dir_wcc },
    set_attr { wcc_data },
    symlink { dir_wcc },
    write { wcc_data },
);
