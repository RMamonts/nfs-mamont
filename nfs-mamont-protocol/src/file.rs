//! Wire file handle, name and path types, as defined by RFC 1813.
//!
//! [`Handle`] is the on-wire `nfs_fh3`; the first two of its bytes carry the
//! [`BackendId`] of the backend that owns the object, the rest is opaque to
//! the server and interpreted only by that backend. [`Name`] is the `filename3`
//! validated against [`MAX_NAME_LEN`], [`Path`] is the `path` validated against
//! [`MAX_PATH_LEN`].

use std::io;
use std::path::PathBuf;

use crate::consts::nfsv3::NFS3_FHSIZE;

use super::{MAX_NAME_LEN, MAX_PATH_LEN};

/// Identifier of a backend registered in the nfs-mamont server's backend registry.
///
/// Consists of the registry slot the backend occupies and the generation of that slot.
/// The generation changes every time a slot is freed, so file handles issued by a
/// detached backend never resolve to a backend later attached to the same slot.
///
/// Encoded in the first two bytes of every [`Handle`], which limits the server to
/// [`BackendId::SLOTS`] simultaneously attached backends.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BackendId {
    slot: u8,
    generation: u8,
}

impl BackendId {
    /// Number of backends that can be attached at the same time.
    pub const SLOTS: usize = u8::MAX as usize + 1;

    /// Builds a backend id from its slot and generation.
    #[inline]
    pub fn new(slot: u8, generation: u8) -> BackendId {
        BackendId { slot, generation }
    }

    /// Returns the registry slot occupied by the backend.
    #[inline]
    pub fn slot(&self) -> u8 {
        self.slot
    }

    /// Returns the generation of the slot at the time the backend was attached.
    #[inline]
    pub fn generation(&self) -> u8 {
        self.generation
    }

    /// Returns the on-wire representation stored at the start of a [`Handle`].
    #[inline]
    pub(crate) fn to_bytes(self) -> [u8; BACKEND_ID_SIZE] {
        [self.slot, self.generation]
    }

    /// Builds a backend id from the first bytes of a [`Handle`].
    #[inline]
    pub fn from_bytes([slot, generation]: [u8; BACKEND_ID_SIZE]) -> BackendId {
        BackendId { slot, generation }
    }
}

/// Size of the [`BackendId`] part of a [`Handle`], in bytes.
const BACKEND_ID_SIZE: usize = 2;

/// Size of the backend-specific part of a [`Handle`], in bytes.
pub const PAYLOAD_SIZE: usize = NFS3_FHSIZE - BACKEND_ID_SIZE;

/// Unique file identifier.
///
/// Corresponds to the file handle from RFC 1813.
///
/// The first two bytes are the [`BackendId`] (slot, then generation) of the backend
/// that owns the object; the remaining [`PAYLOAD_SIZE`] bytes are opaque to the server
/// and interpreted only by that backend.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Handle([u8; NFS3_FHSIZE]);

impl Handle {
    /// Builds a handle owned by `backend` from a backend-specific `payload`.
    pub fn new(backend: BackendId, payload: [u8; PAYLOAD_SIZE]) -> Self {
        let mut raw = [0u8; NFS3_FHSIZE];
        raw[..BACKEND_ID_SIZE].copy_from_slice(&backend.to_bytes());
        raw[BACKEND_ID_SIZE..].copy_from_slice(&payload);
        Handle(raw)
    }

    /// Returns the id of the backend that owns the object behind this handle.
    #[inline]
    pub fn backend_id(&self) -> BackendId {
        BackendId::from_bytes([self.0[0], self.0[1]])
    }

    /// Returns the backend-specific part of the handle.
    #[inline]
    pub fn payload(&self) -> [u8; PAYLOAD_SIZE] {
        let mut payload = [0u8; PAYLOAD_SIZE];
        payload.copy_from_slice(&self.0[BACKEND_ID_SIZE..]);
        payload
    }

    /// Returns the raw bytes of the handle.
    #[inline]
    pub fn as_bytes(&self) -> &[u8; NFS3_FHSIZE] {
        &self.0
    }

    /// Consumes the handle and returns its raw bytes.
    #[inline]
    pub fn into_bytes(self) -> [u8; NFS3_FHSIZE] {
        self.0
    }

    /// Builds a handle from raw bytes as received from the NFS client.
    #[inline]
    pub fn from_bytes(bytes: [u8; NFS3_FHSIZE]) -> Self {
        Handle(bytes)
    }
}

/// A validated wrapper around a `String` representing a name.
///
/// [`Name`] ensures that the inner string does not exceed [`MAX_NAME_LEN`].
/// It provides safe construction, accessors, and conversion back into the
/// owned inner [`String`].
#[derive(Debug, PartialEq, Clone)]
pub struct Name(String);

impl Name {
    /// Creates a new [`Name`] after validating its length.
    ///
    /// # Errors
    ///
    /// Returns an error if `name.len() > MAX_NAME_LEN`.
    pub fn new(name: String) -> io::Result<Self> {
        if name.len() > MAX_NAME_LEN {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "name too long"));
        }
        if name.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "name is empty"));
        }
        if name.contains('/') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "name contains path separator",
            ));
        }
        Ok(Name(name))
    }

    /// Consumes the wrapper and returns the inner [`String`].
    #[inline]
    pub fn into_inner(self) -> String {
        self.0
    }

    /// Returns the inner name as a string slice.
    #[inline]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A validated wrapper around a [`PathBuf`].
///
/// [`Path`] ensures that the provided path string does not exceed
/// [`MAX_PATH_LEN`]. It offers safe construction, accessors, and
/// conversion back into the owned [`PathBuf`].
#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct Path(PathBuf);

impl Path {
    /// Creates a new [`Path`] from a string after validating its length.
    ///
    /// # Errors
    ///
    /// Returns an error if `path.len() > MAX_PATH_LEN`.
    pub fn new(path: String) -> io::Result<Self> {
        if path.len() > MAX_PATH_LEN {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "path too long"));
        }
        if path.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "path is empty"));
        }
        Ok(Path(PathBuf::from(path)))
    }

    /// Consumes the wrapper and returns the inner [`PathBuf`].
    #[inline]
    pub fn into_inner(self) -> PathBuf {
        self.0
    }

    /// Returns the inner path as a `&Path`.
    #[inline]
    pub fn as_path(&self) -> &std::path::Path {
        self.0.as_path()
    }
}
