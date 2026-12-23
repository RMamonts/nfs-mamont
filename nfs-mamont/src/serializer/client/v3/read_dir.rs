use std::io::{Result, Write};

use nfs_mamont_protocol::v3::consts::NFS3_COOKIEVERFSIZE;
use nfs_mamont_protocol::v3::types::read_dir::{Args, CookieVerifier};

use crate::serializer::array;
use crate::serializer::files::file_handle;
use crate::serializer::{u32, u64};

/// Serializes [`CookieVerifier`].
pub fn serialize_cookie_verifier(dest: &mut impl Write, verifier: CookieVerifier) -> Result<()> {
    array::<NFS3_COOKIEVERFSIZE>(dest, verifier.raw())
}

/// Serializes the arguments [`Args`] for an NFSv3 `READDIR` operation to the provided `Write` destination.
pub fn read_dir_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    file_handle(dest, arg.dir)
        .and_then(|_| u64(dest, arg.cookie.raw()))
        .and_then(|_| serialize_cookie_verifier(dest, arg.cookie_verifier))
        .and_then(|_| u32(dest, arg.count))
}
