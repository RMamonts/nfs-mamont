use crate::auth::Credential;
use crate::vfs::nfsv3;
use crate::vfs::nfsv3::get_attr;
use crate::BackendId;

/// File system identifier representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FsId {
    /// Single 64-bit file system identifier.
    Single(u64),
    /// Two-component `(major, minor)` file system identifier.
    MajorMinor { major: u64, minor: u64 },
}

/// Uniquely identifies a file system object across backends and protocols for lock management.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId {
    backend: BackendId,
    fs_id: FsId,
    file_id: u64,
}

impl ObjectId {
    /// Creates a new `ObjectId` from the backend ID, `fs_id` and `file_id'.
    #[inline]
    pub const fn new(backend: BackendId, fs_id: FsId, file_id: u64) -> Self {
        Self { backend, fs_id, file_id }
    }

    /// Constructor of the NFSv3 attributes.
    #[inline]
    pub const fn from_v3_attr(backend: BackendId, attr: &nfsv3::file::Attr) -> Self {
        Self::new(backend, FsId::Single(attr.fs_id), attr.file_id)
    }

    /// Returns the ID of the backend that the object belongs to.
    #[inline]
    pub const fn backend(&self) -> BackendId {
        self.backend
    }

    /// Returns the file system identifier (`fsid`).
    #[inline]
    pub const fn fs_id(&self) -> FsId {
        self.fs_id
    }

    /// Returns the unique object number inside the file system (`fileid` /`inode').
    #[inline]
    pub const fn file_id(&self) -> u64 {
        self.file_id
    }

    /// Retrieves the [`ObjectId`] for NFSv3 [`nfsv3::file::Handle`] by requesting attributes via [`get_attr::GetAttr`].
    pub async fn resolve_v3<V: get_attr::GetAttr>(
        vfs: &V,
        handle: nfsv3::file::Handle,
        cred: &Credential,
    ) -> Result<Self, nfsv3::Error> {
        let backend = handle.backend_id();
        let res =
            vfs.get_attr(get_attr::Args { file: handle }, cred).await.map_err(|fail| fail.error)?;

        Ok(Self::from_v3_attr(backend, &res.object))
    }
}
