//! Mount version 3 Umnt procedure (Procedure 3) wire types.
//!
//! As defined in RFC 1813 section 5.2.3.
//! <https://datatracker.ietf.org/doc/html/rfc1813#section-5.2.3>.

use crate::file;

/// Arguments for the Unmount operation, containing the path to be unmounted.
#[derive(Debug, Eq, PartialEq)]
pub struct Args {
    pub dirpath: file::Path,
}
