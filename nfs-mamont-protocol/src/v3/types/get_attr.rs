//! On-wire result types of the NFSv3 `getattr3` procedure.

use crate::file::Handle;
use crate::{Attr, Error};

/// Arguments of the NFSv3 `getattr3` procedure.
pub struct Args {
    /// File handle of an object whose attributes are to be retrieved.
    pub file: Handle,
}

/// Success result.
pub struct Success {
    pub object: Attr,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
}
