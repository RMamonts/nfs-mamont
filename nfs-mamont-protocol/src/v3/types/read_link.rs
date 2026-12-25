//! On-wire result types of the NFSv3 `readlink3` procedure.

use crate::file::{Handle, Path};
use crate::{Attr, Error};

/// Arguments of the NFSv3 `readlink3` procedure.
pub struct Args {
    /// The file handle for a symbolic link (a file system object of type `Symlink`).
    pub file: Handle,
}

/// Success result.
pub struct Success {
    /// The post-operation attributes for the symbolic link.
    pub symlink_attr: Option<Attr>,
    /// The data associated with the symbolic link.
    pub data: Path,
}

/// Fail result.
pub struct Fail {
    /// The post-operation attributes for the symbolic link.
    pub symlink_attr: Option<Attr>,
    /// Error on failure.
    pub error: Error,
}
