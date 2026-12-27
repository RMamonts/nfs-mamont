//! On-wire result types of the NFSv3 `rmdir3` procedure.

use crate::{Error, WccData};

use super::dir_op::DirOpArgs;

/// Arguments of the NFSv3 `rmdir3` procedure.
pub struct Args {
    /// A [`DirOpArgs`] structure identifying the directory entry
    /// to be removed.
    pub object: DirOpArgs,
}

/// Success result.
pub struct Success {
    /// Weak cache consistency data for the directory.
    pub wcc_data: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the directory.
    pub dir_wcc: WccData,
}
