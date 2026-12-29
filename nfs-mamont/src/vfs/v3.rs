//! NFSv3 virtual file system interface: the [`Vfs`] trait and the [`NfsRes`]
//! result wrapper.
//!
//! [`NfsRes`] is a server-internal wrapper of procedure results used by the
//! dispatcher; backend implementations only deal with [`Vfs`] methods.
//!
//! Future NFS protocol versions will get their own modules next to this one.

use nfs_mamont_protocol::v3;
use nfs_mamont_protocol::v3::types::{
    access, commit, create, fs_info, fs_stat, get_attr, link, lookup, mk_dir, mk_node, path_conf,
    read, read_dir, read_dir_plus, read_link, remove, rename, rm_dir, set_attr, symlink, write,
};
use nfs_mamont_protocol::{Buffer, Error};

use crate::rpc::auth::Credential;

#[trait_variant::make(Send)]
pub trait Vfs<B: Buffer> {
    /// Determines the access rights that a user, as identified by the credentials
    /// in the request, has with respect to a file system object.
    ///
    /// The results of this procedure are necessarily advisory in
    /// nature.  That is, a return status of [`Ok`] and the
    /// appropriate bit set in the bit mask does not imply that
    /// such access will be allowed to the file system object in
    /// the future, as access rights can be revoked by the server
    /// at any time.
    async fn access(
        &self,
        args: access::Args,
        cred: &Credential,
    ) -> Result<access::Success, access::Fail>;

    /// Forces or flushes data to stable storage that was previously written.
    async fn commit(
        &self,
        args: commit::Args,
        cred: &Credential,
    ) -> Result<commit::Success, commit::Fail>;

    /// Creates a [`nfs_mamont_protocol::Type::Regular`] file.
    async fn create(
        &self,
        args: create::Args,
        cred: &Credential,
    ) -> Result<create::Success, create::Fail>;

    /// Retrieves nonvolatile file system state information and general information.
    async fn fs_info(
        &self,
        args: fs_info::Args,
        cred: &Credential,
    ) -> Result<fs_info::Success, fs_info::Fail>;

    /// Retrieves volatile file system state information.
    async fn fs_stat(
        &self,
        args: fs_stat::Args,
        cred: &Credential,
    ) -> Result<fs_stat::Success, fs_stat::Fail>;

    /// Retrieves the attributes for a specified file system object.
    async fn get_attr(
        &self,
        args: get_attr::Args,
        cred: &Credential,
    ) -> Result<get_attr::Success, get_attr::Fail>;

    /// Creates a hard link from [`link::Args::file`] to [`link::Args::link`], in the
    /// directory.
    ///
    /// Changes to any property of the hard-linked files are reflected in all of the
    /// linked files.
    ///
    /// [`link::Args::file`] and [`link::Args::link`] must reside on the same file system
    /// and server, means that the fsid fields in the attributes for the directories are
    /// the same. If they reside on different file systems, the error,
    /// [`nfs_mamont_protocol::Error::XDev`], is returned.
    ///
    /// On some servers, the filenames, "." and "..", are illegal for link names.
    /// In addition, the link name cannot be an alias for the target directory. These
    /// servers will return the error,
    /// [`nfs_mamont_protocol::Error::InvalidArgument`], in these cases.
    async fn link(&self, args: link::Args, cred: &Credential) -> Result<link::Success, link::Fail>;

    /// Searches a directory for a specific name and returns the file handle for the
    /// corresponding file system object.
    ///
    /// Note that this procedure does not follow symbolic links.
    async fn lookup(
        &self,
        args: lookup::Args,
        cred: &Credential,
    ) -> Result<lookup::Success, lookup::Fail>;

    /// Creates a new subdirectory.
    ///
    /// Returns [`nfs_mamont_protocol::Error::Exist`] for "." or ".." `name`.
    async fn mk_dir(
        &self,
        args: mk_dir::Args,
        cred: &Credential,
    ) -> Result<mk_dir::Success, mk_dir::Fail>;

    /// Creates a new special file of the type `what`.
    ///
    /// If the server does not support any of the defined types, the error,
    /// [`nfs_mamont_protocol::Error::NotSupported`], should be returned.
    ///
    /// Otherwise, if the server does not support the target type the error,
    /// [`nfs_mamont_protocol::Error::BadType`], should be returned.
    async fn mk_node(
        &self,
        args: mk_node::Args,
        cred: &Credential,
    ) -> Result<mk_node::Success, mk_node::Fail>;

    /// Retrieves the pathconf information for a file or directory.
    async fn path_conf(
        &self,
        args: path_conf::Args,
        cred: &Credential,
    ) -> Result<path_conf::Success, path_conf::Fail>;

    /// Reads data from a file into a server-provided buffer.
    ///
    /// The `data` buffer is allocated by NFS-Mamont allocator and must be
    /// filled by implementation. This keeps allocation policy under server control.
    ///
    /// The implementation must guarantee that [`read::SuccessHeader::count`] does not
    /// exceed the size of the `data` buffer. Otherwise, a serialization error
    /// will occur and the server will not be able to send a reply.
    async fn read(
        &self,
        args: read::Args,
        data: B,
        cred: &Credential,
    ) -> Result<read::Success<B>, read::Fail>;

    /// Retrieves a variable number of entries, in sequence, from a directory.
    ///
    /// If the server detects that the cookie is no longer valid, the server will
    /// reject the request with the status,
    /// [`nfs_mamont_protocol::Error::BadCookie`].
    ///
    /// The server may return fewer than [`read_dir::Args::count`] bytes of
    /// XDR-encoded entries. The [`read_dir::Args::count`] specified by the
    /// client in the request should be greater than or equal to the server's
    /// preferred transfer size from
    /// [`nfs_mamont_protocol::v3::types::fs_info::Success::read_dir_pref`].
    async fn read_dir(
        &self,
        args: read_dir::Args,
        cred: &Credential,
    ) -> Result<read_dir::Success, read_dir::Fail>;

    /// Retrieves a variable number of entries from a file system directory and
    /// returns complete information about each.
    async fn read_dir_plus(
        &self,
        args: read_dir_plus::Args,
        cred: &Credential,
    ) -> Result<read_dir_plus::Success, read_dir_plus::Fail>;

    /// Reads the data associated with a symbolic link.
    ///
    /// The operation is only allowed on objects of type
    /// [`nfs_mamont_protocol::Type::Symlink`]. The server should return the error,
    /// [`nfs_mamont_protocol::Error::InvalidArgument`], if the object is not of
    /// type, [`nfs_mamont_protocol::Type::Symlink`].
    async fn read_link(
        &self,
        args: read_link::Args,
        cred: &Credential,
    ) -> Result<read_link::Success, read_link::Fail>;

    /// Removes (deletes) an entry from a directory.
    async fn remove(
        &self,
        args: remove::Args,
        cred: &Credential,
    ) -> Result<remove::Success, remove::Fail>;

    /// Renames the file in the directory.
    ///
    /// The operation is required to be atomic to the client.
    ///
    /// [`rename::Args::to`] and [`rename::Args::from`] must reside on the same
    /// file system and server, means that the fsid fields in the attributes for
    /// the directories are the same. If they reside on different file systems,
    /// the error, [`nfs_mamont_protocol::Error::XDev`], is returned.
    ///
    /// Even though the operation is atomic, the status,
    /// [`nfs_mamont_protocol::Error::TooManyLinks`], may be returned if the
    /// server used a `"unlink/link/unlink"` sequence internally.
    ///
    /// A file handle may or may not become stale on a rename. However, server
    /// implementors are strongly encouraged to attempt to keep file handles from
    /// becoming stale in this fashion.
    ///
    /// On some servers, the filenames, "." and "..", are illegal as either
    /// `from.name` or `to.name`. In addition, neither [`rename::Args::from`] nor
    /// [`rename::Args::to`] names can be an alias for [`rename::Args::from`]
    /// dir. These servers will return the error,
    /// [`nfs_mamont_protocol::Error::InvalidArgument`], in these cases.
    ///
    /// If the directory, [`rename::Args::to`] dir, already contains an entry with
    /// the name, [`rename::Args::to`] name, the source object must be compatible
    /// with the target: either both are non-directories or both are directories
    /// and the target must be empty. If compatible, the existing target is
    /// removed before the rename occurs. If they are not compatible or if the
    /// target is a directory but not empty, the server should return the error,
    /// [`nfs_mamont_protocol::Error::Exist`].
    ///
    /// If arguments pairs refer to the same file (they might be hard links of
    /// each other), then the rename should perform no action and return
    /// [`rename::Success`].
    async fn rename(
        &self,
        args: rename::Args,
        cred: &Credential,
    ) -> Result<rename::Success, rename::Fail>;

    /// Removes (deletes) a subdirectory from a directory.
    ///
    /// On some servers, the filename, ".", is illegal. These servers will return
    /// the error, [`nfs_mamont_protocol::Error::InvalidArgument`].
    ///
    /// On some servers, the filename, "..", is illegal. These servers will return
    /// the error, [`nfs_mamont_protocol::Error::Exist`].
    async fn rm_dir(
        &self,
        args: rm_dir::Args,
        cred: &Credential,
    ) -> Result<rm_dir::Success, rm_dir::Fail>;

    /// Changes one or more of the attributes of a file system object on the server.
    ///
    /// If [`set_attr::Args::guard`] is [`Some`] and object ctime differs from the
    /// guard one then implementation must preserve the object attributes and
    /// must return a status of [`nfs_mamont_protocol::Error::NotSync`].
    ///
    /// The operation is not guaranteed atomic. A failed [`Vfs::set_attr`]
    /// may partially change a file's attributes.
    ///
    /// The [`set_attr::Args::new_attr`] size field is used to request changes to
    /// the size of a file. A value of `0` causes the file to be truncated, a
    /// value less then the current size of the file causes data from new size to
    /// the end off the file to be discarded, and a size greater than the current
    /// size of the file causes logically zeroed data bytes to be added to the
    /// end of the file. Implementation are free to implement this using holes or
    /// actual zero data bytes. Implementation must support extending the file
    /// size.
    ///
    /// Changing the size of a file with [`Vfs::set_attr`] indirectly
    /// changes the `mtime`.
    ///
    /// [`nfs_mamont_protocol::Error::InvalidArgument`] may be returned
    /// - if implementation can not store a uid or gid in its own representation
    /// - if implementation can only support 32 bit offset and sizes,
    ///   and [`Vfs::set_attr`] request to set the size of a file to larger than
    ///   can be represented in 32 bit.
    async fn set_attr(
        &self,
        args: set_attr::Args,
        cred: &Credential,
    ) -> Result<set_attr::Success, set_attr::Fail>;

    /// Creates a new symbolic link.
    ///
    /// Returns [`nfs_mamont_protocol::Error::Exist`] for "." or ".." `name`.
    ///
    /// For symbolic links, the actual file system node and its contents are
    /// expected to be created in a single atomic operation. That is, once the
    /// symbolic link is visible, there must not be a window where a
    /// [`Vfs::read_link`] would fail or return incorrect data.
    async fn symlink(
        &self,
        args: symlink::Args,
        cred: &Credential,
    ) -> Result<symlink::Success, symlink::Fail>;

    /// Writes data to a file.
    ///
    /// Some implementations may return [`nfs_mamont_protocol::Error::NoSpace`]
    /// instead of [`nfs_mamont_protocol::Error::QuotaExceeded`] when a user's
    /// quota is exceeded.
    ///
    /// If the `file` system object type was not a
    /// [`nfs_mamont_protocol::Type::Regular`] file,
    /// [`nfs_mamont_protocol::Error::InvalidArgument`] is returned.
    async fn write(
        &self,
        args: write::Args<B>,
        cred: &Credential,
    ) -> Result<write::Success, write::Fail>;
}
/// Wrapper for all supported NFSv3 procedure result types coming from [`Vfs`].
pub enum NfsRes<B: Buffer> {
    Null,
    GetAttr(std::result::Result<v3::types::get_attr::Success, v3::types::get_attr::Fail>),
    SetAttr(std::result::Result<v3::types::set_attr::Success, v3::types::set_attr::Fail>),
    LookUp(std::result::Result<v3::types::lookup::Success, v3::types::lookup::Fail>),
    Access(std::result::Result<v3::types::access::Success, v3::types::access::Fail>),
    ReadLink(std::result::Result<v3::types::read_link::Success, v3::types::read_link::Fail>),
    Read(std::result::Result<v3::types::read::Success<B>, v3::types::read::Fail>),
    Write(std::result::Result<v3::types::write::Success, v3::types::write::Fail>),
    Create(std::result::Result<v3::types::create::Success, v3::types::create::Fail>),
    MkDir(std::result::Result<v3::types::mk_dir::Success, v3::types::mk_dir::Fail>),
    SymLink(std::result::Result<v3::types::symlink::Success, v3::types::symlink::Fail>),
    MkNod(std::result::Result<v3::types::mk_node::Success, v3::types::mk_node::Fail>),
    Remove(std::result::Result<v3::types::remove::Success, v3::types::remove::Fail>),
    RmDir(std::result::Result<v3::types::rm_dir::Success, v3::types::rm_dir::Fail>),
    Rename(std::result::Result<v3::types::rename::Success, v3::types::rename::Fail>),
    Link(std::result::Result<v3::types::link::Success, v3::types::link::Fail>),
    ReadDir(std::result::Result<v3::types::read_dir::Success, v3::types::read_dir::Fail>),
    ReadDirPlus(
        std::result::Result<v3::types::read_dir_plus::Success, v3::types::read_dir_plus::Fail>,
    ),
    FsStat(std::result::Result<v3::types::fs_stat::Success, v3::types::fs_stat::Fail>),
    FsInfo(std::result::Result<v3::types::fs_info::Success, v3::types::fs_info::Fail>),
    PathConf(std::result::Result<v3::types::path_conf::Success, v3::types::path_conf::Fail>),
    Commit(std::result::Result<v3::types::commit::Success, v3::types::commit::Fail>),
}

impl<B: Buffer> NfsRes<B> {
    /// Returns the domain error when the NFS result variant is `Err`, if present.
    pub fn error_from_response(&self) -> Option<Error> {
        match self {
            NfsRes::Null => None,
            NfsRes::GetAttr(Err(err)) => Some(err.error),
            NfsRes::SetAttr(Err(err)) => Some(err.error),
            NfsRes::LookUp(Err(err)) => Some(err.error),
            NfsRes::Access(Err(err)) => Some(err.error),
            NfsRes::ReadLink(Err(err)) => Some(err.error),
            NfsRes::Read(Err(err)) => Some(err.error),
            NfsRes::Write(Err(err)) => Some(err.error),
            NfsRes::Create(Err(err)) => Some(err.error),
            NfsRes::MkDir(Err(err)) => Some(err.error),
            NfsRes::SymLink(Err(err)) => Some(err.error),
            NfsRes::MkNod(Err(err)) => Some(err.error),
            NfsRes::Remove(Err(err)) => Some(err.error),
            NfsRes::RmDir(Err(err)) => Some(err.error),
            NfsRes::Rename(Err(err)) => Some(err.error),
            NfsRes::Link(Err(err)) => Some(err.error),
            NfsRes::ReadDir(Err(err)) => Some(err.error),
            NfsRes::ReadDirPlus(Err(err)) => Some(err.error),
            NfsRes::FsStat(Err(err)) => Some(err.error),
            NfsRes::FsInfo(Err(err)) => Some(err.error),
            NfsRes::PathConf(Err(err)) => Some(err.error),
            NfsRes::Commit(Err(err)) => Some(err.error),
            _ => None,
        }
    }
}
