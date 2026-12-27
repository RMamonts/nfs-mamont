//! On-wire result types of the NFSv3 `link3` procedure.

use crate::file::Handle;
use crate::{Attr, Error, WccData};

use super::dir_op::DirOpArgs;

/// Arguments of the NFSv3 `link3` procedure.
pub struct Args {
    /// The file handle for the existing file system object.
    pub file: Handle,
    /// The location of the link to be created
    pub link: DirOpArgs,
}

/// Success result.
pub struct Success {
    /// The post-operation attributes of the file system object identified by `file`.
    pub file_attr: Option<Attr>,
    /// Weak cache consistency data for the directory, `link_dir`.
    pub dir_wcc: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The post-operation attributes of the file system object identified by `file`.
    pub file_attr: Option<Attr>,
    /// Weak cache consistency data for the directory, `dir`.
    pub dir_wcc: WccData,
}
