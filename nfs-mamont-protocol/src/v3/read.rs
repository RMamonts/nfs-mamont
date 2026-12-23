//! On-wire result types of the NFSv3 `read3` procedure.

use crate::file::Handle;
use crate::{Attr, Buffer, Error};

/// Arguments of the NFSv3 `read3` procedure.
pub struct Args {
    /// The file handle of the file from which data is to be read.
    /// This must identify a file system object of type [`crate::Type::Regular`],
    /// otherwise the error, [`crate::Error::InvalidArgument`], is returned.
    pub file: Handle,
    /// The position within file at which the read is to begin. If
    /// `offset` is greater than or equal to the size of the file, the [`Success`] is
    /// returned with `count` set to 0
    pub offset: u64,
    /// The number of bytes of data that are to be read. If count is `0`, the
    /// read succeeds and returns `0` bytes of data. Must be less than or equal
    /// to the value of the server's [`super::fs_info::Success::read_max`] field. If greater,
    /// the server may return fewer bytes, resulting in a short read.
    pub count: u32,
}

/// Success result.
pub struct Success<B: Buffer> {
    /// The attributes of the file on completion of the read.
    pub head: SuccessHeader,
    /// The counted data read from the file.
    pub data: B,
}

pub struct SuccessHeader {
    /// The attributes of the file on completion of the read.
    pub file_attr: Option<Attr>,
    /// The number of bytes of data returned by the read.
    pub count: u32,
    /// If the read ended at the end-of-file.
    pub eof: bool,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The post-operation attributes of the file.
    pub file_attr: Option<Attr>,
}
