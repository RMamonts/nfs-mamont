//! On-wire result types of the NFSv3 `readdir3` procedure.

use crate::consts::nfsv3::NFS3_COOKIEVERFSIZE;
use crate::file::{Handle, Name};
use crate::{Attr, Error};

/// Identifies a point in the directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cookie(u64);

impl Cookie {
    /// Creates a new `Cookie` instance.
    ///
    /// ### Arguments
    /// * `val` - A 64-bit unsigned integer representing a specific point
    ///   in the directory, as returned by the server in a directory entry.
    ///
    /// ### Returns
    /// * A `Cookie` wrapping the provided value.
    #[inline]
    pub fn new(val: u64) -> Self {
        Self(val)
    }

    /// Retrieves the raw 64-bit value of the cookie.
    ///
    /// ### Returns
    /// * The internal `u64` value.
    #[inline]
    pub fn raw(self) -> u64 {
        self.0
    }

    /// Checks if the cookie is the initial zero value.
    ///
    /// ### Returns
    /// * `true` if the value is 0. In the first `READDIR` request for a directory,
    ///   this should be set to 0 to start reading from the first entry.
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Verifies that point identified by [`Cookie`] is still valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CookieVerifier([u8; NFS3_COOKIEVERFSIZE]);

impl CookieVerifier {
    /// Creates a new `CookieVerifier` instance.
    ///
    /// ### Arguments
    /// * `val` - An 8-byte array used to verify the cookie's
    ///   validity across multiple `READDIR` requests.
    ///
    /// ### Returns
    /// * A `CookieVerifier` wrapping the byte array.
    #[inline]
    pub fn new(val: [u8; NFS3_COOKIEVERFSIZE]) -> Self {
        Self(val)
    }

    /// Retrieves the raw byte array of the verifier.
    ///
    /// ### Returns
    /// * The internal `[u8; 8]` array.
    #[inline]
    pub fn raw(self) -> [u8; NFS3_COOKIEVERFSIZE] {
        self.0
    }

    /// Checks if the verifier is the initial zero value.
    ///
    /// ### Returns
    /// * `true` if the array is all zeros. In the first `READDIR` request, the
    ///   verifier must be set to 0.
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == [0; NFS3_COOKIEVERFSIZE]
    }
}

// not exactly as in RFC, but possible
pub struct Entry {
    /// Since UNIX clients give a special meaning to the fileid
    /// value zero, UNIX clients should be careful to map zero
    /// fileid values to some other value and servers should try
    /// to avoid sending a zero fileid.
    pub file_id: u64,
    pub file_name: Name,
    pub cookie: Cookie,
}

/// Arguments of the NFSv3 `readdir3` procedure.
pub struct Args {
    /// The file handle for the directory to be read.
    pub dir: Handle,
    /// This should be set to `0` in the first request to read the directory.
    /// On subsequent requests, it should be a cookie as returned by the server.
    pub cookie: Cookie,
    /// This should be set to `0` in the first request to read the directory.
    /// On subsequent requests, it should be a cookie_verifier as returned by the server. The
    /// cookie_verifier must match that returned in which the cookie was acquired.
    pub cookie_verifier: CookieVerifier,
    /// The maximum size of the [`Success`] structure, in bytes. The size must include
    /// all XDR overhead. The server is free to return less than count bytes of data.
    pub count: u32,
}

// Success result.
pub struct Success {
    pub dir_attr: Option<Attr>,
    /// The cookie verifier.
    pub cookie_verifier: CookieVerifier,
    /// Zero or more directory [`Entry`] entries. Represent linked list of [`Entry`]
    pub entries: Vec<Entry>,
    /// `true` if the end of the directory has been reached for this request.
    pub eof: bool,
}

/// Fail result.
pub struct Fail {
    /// Error on failure.
    pub error: Error,
    /// The attributes of the directory, `dir`.
    pub dir_attr: Option<Attr>,
}
