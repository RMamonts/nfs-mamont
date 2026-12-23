//! On-wire result types of the NFSv3 `mkdir3` procedure.

use crate::file::Handle;
use crate::{Attr, Error, WccData};

use super::dir_op::DirOpArgs;
use super::set_attr::NewAttr;

/// Arguments of the NFSv3 `mkdir3` procedure.
pub struct Args {
    /// The location of the subdirectory to be created.
    pub object: DirOpArgs,
    /// The initial attributes for the subdirectory.
    pub attr: NewAttr,
}

/// Success result.
pub struct Success {
    /// The file handle for the newly created directory.
    pub file: Option<Handle>,
    /// The attributes for the newly created subdirectory.
    pub attr: Option<Attr>,
    /// Weak cache consistency data for the directory of creation.
    pub wcc_data: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the directory of creation.
    pub dir_wcc: WccData,
}
