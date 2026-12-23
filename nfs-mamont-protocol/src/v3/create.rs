//! On-wire result types of the NFSv3 `create3` procedure.

use num_derive::{FromPrimitive, ToPrimitive};

use crate::consts::nfsv3::NFS3_CREATEVERFSIZE;
use crate::file::Handle;
use crate::{Attr, Error, WccData};

use super::dir_op::DirOpArgs;
use super::set_attr::NewAttr;

/// Opaque byte array of `NFS3_CREATEVERFSIZE` size used in `How`
pub struct Verifier(pub [u8; NFS3_CREATEVERFSIZE]);

/// Describes how the server is to handle the file creation.
pub enum How {
    /// Means that the file should be created without checking
    /// for the existence of a duplicate file in the same
    /// directory with initial attributes for the file.
    Unchecked(NewAttr),
    /// Specifies that the server should check for the presence
    /// of a duplicate file before performing the create and
    /// should fail the request with [`Error::Exist`] if a
    /// duplicate file exists.
    ///
    /// If the file does not exist, the request is performed as
    /// described for [`How::Unchecked`].
    Guarded(NewAttr),
    /// Specifies that the server is to follow exclusive creation
    /// semantics, using the verifier to ensure exclusive creation
    /// of the target. No attributes provided in this case, since the
    /// server may use the target file metadata to store the [`Verifier`].
    Exclusive(Verifier),
}

/// Describes codes of [`How`] branches as integers.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromPrimitive, ToPrimitive)]
pub enum HowMode {
    Unchecked = 0,
    Guarded = 1,
    Exclusive = 2,
}

/// Arguments of the NFSv3 `create3` procedure.
pub struct Args {
    /// The location of the file to be created.
    pub object: DirOpArgs,
    /// The file creation mode. See [`How`] documentation.
    pub how: How,
}

/// Success result.
pub struct Success {
    /// The file handle of the newly created regular file.
    pub file: Option<Handle>,
    /// The attributes of the regular file just created.
    pub attr: Option<Attr>,
    /// Weak cache consistency data for the directory of creation.
    pub wcc_data: WccData,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// Weak cache consistency data for the directory.
    pub wcc_data: WccData,
}
