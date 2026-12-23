//! Implements parsing for [`create::Args`] structure.
use std::io::Read;

use nfs_mamont_protocol::v3::consts::NFS3_CREATEVERFSIZE;
use nfs_mamont_protocol::v3::types::create;
use nfs_mamont_protocol::v3::types::create::{HowMode, Verifier};

use crate::parser::nfsv3::file;
use crate::parser::nfsv3::file::file_name;
use crate::parser::nfsv3::set_attr::new_attr;
use crate::parser::primitive::{array, variant};
use crate::parser::Result;

/// Parses a [`create::How`] enum from the provided `Read` source.
pub fn how(src: &mut impl Read) -> Result<create::How> {
    match variant::<HowMode>(src)? {
        HowMode::Unchecked => Ok(create::How::Unchecked(new_attr(src)?)),
        HowMode::Guarded => Ok(create::How::Guarded(new_attr(src)?)),
        HowMode::Exclusive => {
            Ok(create::How::Exclusive(Verifier(array::<{ NFS3_CREATEVERFSIZE }>(src)?)))
        }
    }
}

/// Parses the arguments for an NFSv3 `CREATE` operation from the provided `Read` source.
pub fn args(src: &mut impl Read) -> Result<create::Args> {
    Ok(create::Args {
        object: nfs_mamont_protocol::v3::types::dir_op::DirOpArgs {
            dir: file::handle(src)?,
            name: file_name(src)?,
        },
        how: how(src)?,
    })
}
