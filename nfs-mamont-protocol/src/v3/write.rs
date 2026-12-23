//! On-wire result types of the NFSv3 `write3` procedure.

use num_derive::{FromPrimitive, ToPrimitive};

use crate::consts::nfsv3::NFS3_WRITEVERFSIZE;
use crate::file::Handle;
use crate::{Buffer, Error, WccData};

/// Enum describing servers behaviour after performing write:
///
/// If `stable` is [`StableHow::FileSync`], the server must commit the data
/// written plus all file system metadata to stable storage before returning results.
/// If `stable` is [`StableHow::DataSync`], then server must commit all of the data
/// to stable storage and enough of the metadata to retrieve the data before returning.
/// If `stable` is [`StableHow::Unstable`], the server is free to commit any part of the
/// `data` and the metadata to stable storage, including all or none, before returning a reply
/// the client. There is no guarantee whether or when any uncommitted data will subsequently be
/// committed to stable storage.
#[repr(u32)]
#[derive(Clone, Copy, Eq, PartialEq, FromPrimitive, ToPrimitive, Debug)]
pub enum StableHow {
    Unstable = 0,
    DataSync = 1,
    FileSync = 2,
}

/// Opaque byte array of [`NFS3_WRITEVERFSIZE`] used in [`Success`]
pub struct Verifier(pub [u8; NFS3_WRITEVERFSIZE]);

/// Arguments of the NFSv3 `write3` procedure.
pub struct Args<B: Buffer> {
    /// The file handle for the file to which data is to be written.
    /// This must identify a file system object of type [`crate::Type::Regular`].
    pub file: Handle,
    /// The position within file at which the write is to begin.
    pub offset: u64,
    /// Size of data in buffer
    pub size: u32,
    /// Server's behaviour after performing write
    pub stable: StableHow,
    /// The data to be written to the file.
    ///
    /// The size of data must be less than or equal to the value of the server's
    /// [`super::fs_info::Success::write_max`] field. If greater, the server may write fewer bytes,
    /// resulting in a short write.
    pub data: B,
}

/// Equal to [`Args`], used to separate parsing of the buffer from other fields.
pub struct ArgsPartial {
    /// The file handle for the file to which data is to be written.
    /// This must identify a file system object of type [`crate::Type::Regular`].
    pub file: Handle,
    /// The position within file at which the write is to begin.
    pub offset: u64,
    /// Size of data in `Buffer`.
    pub size: u32,
    /// If `stable` is [`StableHow::FileSync`], the server must commit the data
    /// written plus all file system metadata to stable storage before returning results.
    /// If `stable` is [`StableHow::DataSync`], then server must commit all of the data
    /// to stable storage and enough of the metadata to retrieve the data before returning.
    /// If `stable` is [`StableHow::Unstable`], the server is free to commit any part of the
    /// `data` and the metadata to stable storage, including all or none, before returning a reply
    /// the client. There is no guarantee whether or when any uncommitted data will subsequently be
    /// committed to stable storage.
    pub stable: StableHow,
}

/// Success result.
pub struct Success {
    /// Weak cache consistency data for the file.
    pub file_wcc: WccData,
    /// The number of bytes of data written to the file.
    pub count: u32,
    /// The indication of the level of commitment of the data and metadata.
    pub committed: StableHow,
    /// Cookie used by client to detect server reboot between unstable writes and a later commit3.
    pub verifier: Verifier,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the file.
    pub wcc_data: WccData,
}
