//! On-wire result types of the NFSv3 `access3` procedure.

use crate::file::Handle;
use crate::{Attr, Error};

/// Arguments of the NFSv3 `access3` procedure.
pub struct Args {
    /// File handle for the file system object to which access is to be checked
    pub file: Handle,
    /// Mask of access permissions to check
    pub mask: Mask,
}

/// Success result.
pub struct Success {
    pub object_attr: Option<Attr>,
    pub access: Mask,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    pub object_attr: Option<Attr>,
}

/// Mask of access3 rights.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Mask(u32);

impl Mask {
    pub const READ: u32 = 0x0001;
    pub const LOOKUP: u32 = 0x0002;
    pub const MODIFY: u32 = 0x0004;
    pub const EXTEND: u32 = 0x0008;
    pub const DELETE: u32 = 0x0010;
    pub const EXECUTE: u32 = 0x0020;

    pub const ALL: u32 =
        Self::READ | Self::LOOKUP | Self::MODIFY | Self::EXTEND | Self::DELETE | Self::EXECUTE;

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
