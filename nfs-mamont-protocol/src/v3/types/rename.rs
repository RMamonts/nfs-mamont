//! On-wire result types of the NFSv3 `rename3` procedure.

use crate::{Error, WccData};

use super::dir_op::DirOpArgs;

/// Arguments of the NFSv3 `rename3` procedure.
pub struct Args {
    /// A [`DirOpArgs`] structure identifying the source (the file
    /// system object to be re-named)
    pub from: DirOpArgs,
    /// A [`DirOpArgs`] structure identifying the target (the new
    /// name of the object):
    pub to: DirOpArgs,
}

/// Success result.
pub struct Success {
    /// Weak cache consistency data for the directory, `from_dir`.
    pub from_dir_wcc: WccData,
    /// Weak cache consistency data for the directory, `to_dir`.
    pub to_dir_wcc: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the directory, `from_dir`.
    pub from_dir_wcc: WccData,
    /// Weak cache consistency data for the directory, `to_dir`.
    pub to_dir_wcc: WccData,
}
