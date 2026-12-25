//! On-wire result types of the NFSv3 `lookup3` procedure.

use crate::file::{Handle, Name};
use crate::{Attr, Error};

/// Arguments of the NFSv3 `lookup3` procedure.
pub struct Args {
    /// File handle for the directory to search.
    pub parent: Handle,
    /// File name to be searched for.
    pub name: Name,
}

/// Success result.
pub struct Success {
    pub file: Handle,
    pub file_attr: Option<Attr>,
    pub dir_attr: Option<Attr>,
}

/// Failed result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The post-operation attributes of the directory
    pub dir_attr: Option<Attr>,
}
