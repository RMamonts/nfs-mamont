//! XDR serializers for the NFSv3 `WRITE` procedure.

use std::io;
use std::io::Write;

use nfs_mamont_protocol::v3::types::write;

use crate::serializer::files::wcc_data;
use crate::serializer::{array, u32, variant};

/// Serializes [`write::StableHow`] as the XDR `stable_how` enum discriminant.
fn stable_how(dest: &mut impl Write, how: write::StableHow) -> io::Result<()> {
    variant::<write::StableHow>(dest, how)
}

/// Serializes [`write::Success`] (WRITE3resok body) into XDR.
pub fn result_ok(dest: &mut impl Write, arg: write::Success) -> io::Result<()> {
    wcc_data(dest, arg.file_wcc)?;
    u32(dest, arg.count)?;
    stable_how(dest, arg.committed)?;
    array(dest, arg.verifier.0)
}

/// Serializes [`write::Fail`] (WRITE3resfail body) into XDR.
pub fn result_fail(dest: &mut impl Write, arg: write::Fail) -> io::Result<()> {
    wcc_data(dest, arg.wcc_data)
}
