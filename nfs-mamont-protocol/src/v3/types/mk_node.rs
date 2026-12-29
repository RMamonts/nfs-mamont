//! On-wire result types of the NFSv3 `mknod3` procedure.

use crate::file::Handle;
use crate::{Attr, Device, Error, WccData};

use super::dir_op::DirOpArgs;
use super::set_attr::NewAttr;

/// A discriminated union identifying the type of the special file to be created.
pub enum What {
    /// Create character special file with specified initial attributes and device numbers.
    Char(NewAttr, Device),
    /// Create block special file with specified initial attributes and device numbers.
    Block(NewAttr, Device),
    /// Create socket special file with specified initial attributes.
    Socket(NewAttr),
    /// Create fifo special file with specified initial attributes.
    Fifo(NewAttr),
}

/// Arguments of the NFSv3 `mknod3` procedure.
pub struct Args {
    /// The location of the special file to be created
    pub object: DirOpArgs,
    /// The type of the special file to be created. See [`What`].
    pub what: What,
}

/// Success result.
pub struct Success {
    /// The file handle for the newly created special file.
    pub file: Option<Handle>,
    /// The attributes for the newly created special file.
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
