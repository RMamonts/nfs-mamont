use std::io::{Result, Write};

use nfs_mamont_protocol::v3::types::mk_node::{Args, What};
use nfs_mamont_protocol::{Device, Type};

use crate::serializer::files::dir_op_arg;
use crate::serializer::u32;

use crate::serializer::client::arguments::nfsv3::set_attr::serialize_new_attr;

/// Serializes [`Device`].
fn serialize_device(dest: &mut impl Write, arg: Device) -> Result<()> {
    u32(dest, arg.major).and_then(|_| u32(dest, arg.minor))
}

/// Serializes [`What`].
fn serialize_how(dest: &mut impl Write, what: What) -> Result<()> {
    match what {
        What::Char(attr, fh) => u32(dest, Type::CharacterDevice as u32)
            .and_then(|_| serialize_new_attr(dest, attr))
            .and_then(|_| serialize_device(dest, fh)),
        What::Block(attr, fh) => u32(dest, Type::BlockDevice as u32)
            .and_then(|_| serialize_new_attr(dest, attr))
            .and_then(|_| serialize_device(dest, fh)),
        What::Socket(attr) => {
            u32(dest, Type::Socket as u32).and_then(|_| serialize_new_attr(dest, attr))
        }
        What::Fifo(attr) => {
            u32(dest, Type::Fifo as u32).and_then(|_| serialize_new_attr(dest, attr))
        }
    }
}

/// Serializes the arguments [`Args`] for an NFSv3 `MKNOD` operation to the provided `Write` destination.
pub fn mk_node_args(dest: &mut impl Write, arg: Args) -> Result<()> {
    dir_op_arg(dest, arg.object).and_then(|_| serialize_how(dest, arg.what))
}
