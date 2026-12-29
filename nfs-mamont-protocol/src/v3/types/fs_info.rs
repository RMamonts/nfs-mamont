//! On-wire result types of the NFSv3 `fsinfo3` procedure.

use crate::file::Handle;
use crate::{Attr, Error, Time};

pub struct Properties(u32);

impl Properties {
    pub const LINK: u32 = 0x0001;
    pub const SYMLINK: u32 = 0x0002;
    pub const HOMOGENEOUS: u32 = 0x0008;
    pub const CANSETTIME: u32 = 0x0010;

    pub const ALL: u32 = Self::LINK | Self::SYMLINK | Self::HOMOGENEOUS | Self::CANSETTIME;

    pub fn from_wire(raw: u32) -> Self {
        Self(raw & Self::ALL)
    }

    pub fn bits(self) -> u32 {
        self.0
    }

    pub fn contains(self, flag: u32) -> bool {
        self.0 & flag == flag
    }
}

/// Arguments of the NFSv3 `fsinfo3` procedure.
pub struct Args {
    /// A file handle identifying a mount point in the file system.
    pub root: Handle,
}

/// Success result.
pub struct Success {
    /// The attributes of the file system root.
    pub root_attr: Option<Attr>,
    /// The maximum size in bytes of a read3 request supported by the server.
    /// Any read3 with a number greater than rtmax will result in a short
    /// read of rtmax bytes or less.
    pub read_max: u32,
    /// The preferred size of a read3 request. This should be the same as
    /// rtmax unless there is a clear benefit in performance or efficiency.
    pub read_pref: u32,
    /// The suggested multiple for the size of a read3 request.
    pub read_mult: u32,
    /// The maximum size of a write3 request supported by the server.
    /// In general, the client is limited by [`Self::write_max`] since there is no guarantee that a
    /// server can handle a larger write. Any write3 with a count greater
    /// than [`Self::write_max`] will result in a short write of at most [`Self::write_max`] bytes.
    pub write_max: u32,
    /// The preferred size of a write3 request. This should be
    /// the same as [`Self::write_max`] unless there is a clear benefit in performance or efficiency.
    pub write_pref: u32,
    /// The suggested multiple for the size of a write3 request.
    pub write_mult: u32,
    /// The preferred size of a readdir3 request.
    pub read_dir_pref: u32,
    /// The maximum size of a file on the file system.
    pub max_file_size: u64,
    /// The server time granularity.
    ///
    /// When setting a file time using the setattr3 procedure,
    /// the server guarantees only to preserve times to this accuracy.
    pub time_delta: Time,
    /// A bit mask of file system properties.
    pub properties: Properties,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The attributes of the file system root.
    pub root_attr: Option<Attr>,
}
