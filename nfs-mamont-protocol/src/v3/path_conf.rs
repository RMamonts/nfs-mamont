//! On-wire result types of the NFSv3 `pathconf3` procedure.

use crate::file::Handle;
use crate::{Attr, Error};

/// Arguments of the NFSv3 `pathconf3` procedure.
pub struct Args {
    /// The file handle for the file system object.
    pub file: Handle,
}

/// Success result.
pub struct Success {
    /// The attributes of the object specified by `file`.
    pub file_attr: Option<Attr>,
    /// The maximum number of hard links to an `file`.
    pub link_max: u32,
    /// The maximum length of a component of a filename.
    pub name_max: u32,
    /// If `true`, the server will reject any request that
    /// includes a name longer than [`Self::name_max`] with the error,
    /// [`crate::Error::NameTooLong`].
    ///
    /// If `false`, any length name over [`Self::name_max`] bytes will
    /// be silently truncated to [`Self::name_max`] bytes.
    pub no_trunc: bool,
    /// If `true`, the server will reject any request to change
    /// either the owner or the group associated with a file if
    /// the caller is not the privileged user. (Uid 0.)
    pub chown_restricted: bool,
    /// If `true`, the server file system does not distinguish case when interpreting filenames.
    pub case_insensitive: bool,
    /// If `true`, the server file system will preserve the case of a name during a
    /// create3, mkdir3, mknod3, symlink3, rename3, or link3 operation.
    pub case_preserving: bool,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The attributes of the object specified by `file`.
    pub file_attr: Option<Attr>,
}
