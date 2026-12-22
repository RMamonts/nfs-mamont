//! `nfsstat3` status codes, as defined by RFC 1813.

/// Represents `OK` variant in enum `nfsstat3`, that indicates of successful operation
pub const STATUS_OK: usize = 0;

/// `nfsstat3` status codes, as defined by RFC 1813.
#[repr(u32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, num_derive::ToPrimitive, num_derive::FromPrimitive)]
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
    /// operation. Two examples are attempting a [`crate::vfs::read_link`] on an
    /// object other than a symbolic link or attempting to
    /// [`crate::vfs::set_attr`] a time field on a server that does not support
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
    /// [`crate::vfs::set_attr`] operation.
    NotSync = 10002,
    /// [`crate::vfs::read_dir`] or [`crate::vfs::read_dir_plus`] cookie is stale.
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
