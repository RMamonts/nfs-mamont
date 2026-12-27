//! On-wire result types of the NFSv3 `commit3` procedure.

use crate::file::Handle;
use crate::WccData;

use super::write::Verifier;

/// Arguments of the NFSv3 `commit3` procedure.
pub struct Args {
    /// The file handle for the file to which data is to be flushed.
    pub file: Handle,
    /// The position within the file at which the flush is to begin.
    pub offset: u64,
    /// The number of bytes of data to flush. If count is `0`, a
    /// flush from offset to the end of file is done.
    pub count: u32,
}

/// Success result.
pub struct Success {
    /// Weak cache consistency data for the file.
    pub file_wcc: WccData,
    /// A cookie the client can use to determine whether the server
    /// has rebooted between a write3 call and a subsequent commit3 call.
    pub verifier: Verifier,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: crate::Error,
    /// Weak cache consistency data for the file.
    pub file_wcc: WccData,
}
