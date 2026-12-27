//! On-wire types of the NFSv3 `setattr3` procedure.

use num_derive::{FromPrimitive, ToPrimitive};

use crate::file::Handle;
use crate::{Error, Time, WccData};

/// Guard used by the setattr3 procedure to verify the object `ctime`.
#[derive(Copy, Clone)]
pub struct Guard {
    pub ctime: Time,
}

/// Strategy for updating timestamps via the setattr3 procedure.
#[derive(Copy, Clone)]
pub enum SetTime {
    DontChange,
    ToServer,
    ToClient(Time),
}

/// Wire discriminants of [`SetTime`] (`time_how` in RFC 1813).
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromPrimitive, ToPrimitive)]
pub enum SetTimeMode {
    /// [`SetTime::DontChange`].
    DontChange = 0,
    /// [`SetTime::ToServer`].
    ToServer = 1,
    /// [`SetTime::ToClient`], followed by the time value.
    ToClient = 2,
}

/// Specifies which attributes to update.
pub struct NewAttr {
    pub mode: Option<u32>,
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub size: Option<u64>,
    pub atime: SetTime,
    pub mtime: SetTime,
}

/// Arguments of the NFSv3 `setattr3` procedure.
pub struct Args {
    /// The file handle for the object.
    pub file: Handle,
    /// Structure describing the attributes to be set and the new values for those attributes.
    pub new_attr: NewAttr,
    /// Optionally verify that `ctime` of the object matches the client expectation.
    pub guard: Option<Guard>,
}

/// Success result.
pub struct Success {
    pub wcc_data: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    pub wcc_data: WccData,
}
