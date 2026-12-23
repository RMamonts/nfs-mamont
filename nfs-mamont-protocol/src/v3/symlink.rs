//! On-wire result types of the NFSv3 `symlink3` procedure.

use crate::file::{Handle, Path};
use crate::{Attr, Error, WccData};

use super::dir_op::DirOpArgs;
use super::set_attr::NewAttr;

/// Arguments of the NFSv3 `symlink3` procedure.
pub struct Args {
    /// The location of the symbolic link to be created.
    pub object: DirOpArgs,
    /// The initial attributes for the symbolic link.
    pub attr: NewAttr,
    /// The symbolic link data.
    pub path: Path,
}

/// Success result.
pub struct Success {
    /// The file handle for the newly created symbolic link.
    pub file: Option<Handle>,
    /// The attributes for the newly created symbolic link.
    pub attr: Option<Attr>,
    /// Weak cache consistency data for the directory.
    pub wcc_data: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the directory of creation.
    pub dir_wcc: WccData,
}
