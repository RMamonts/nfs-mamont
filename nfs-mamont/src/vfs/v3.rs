//! NFSv3 virtual file system interface: the [`Vfs`] trait and the [`NfsRes`]
//! result wrapper.
//!
//! [`NfsRes`] is a server-internal wrapper of procedure results used by the
//! dispatcher; backend implementations only deal with [`Vfs`] methods.
//!
//! Future NFS protocol versions will get their own modules next to this one.

use nfs_mamont_protocol::v3::{
    access, commit, create, fs_info, fs_stat, get_attr, link, lookup, mk_dir, mk_node, path_conf,
    read, read_dir, read_dir_plus, read_link, remove, rename, rm_dir, set_attr, symlink, write,
};
use nfs_mamont_protocol::{Buffer, Error};

use crate::rpc::auth::Credential;

#[trait_variant::make(Send)]
pub trait Vfs<B: Buffer> {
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

    /// return the error, [`nfs_mamont_protocol::Error::InvalidArgument`], in these cases.
    async fn link(&self, args: link::Args, cred: &Credential) -> Result<link::Success, link::Fail>;

    /// Note that this procedure does not follow symbolic links.
    async fn lookup(
        &self,
        args: lookup::Args,
        cred: &Credential,
    ) -> Result<lookup::Success, lookup::Fail>;

    /// Returns [`nfs_mamont_protocol::Error::Exist`] for "." or ".." `name`.
    async fn mk_dir(
        &self,
        args: mk_dir::Args,
        cred: &Credential,
    ) -> Result<mk_dir::Success, mk_dir::Fail>;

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

    /// will occur and the server will not be able to send a reply.
    async fn read(
        &self,
        args: read::Args,
        data: B,
        cred: &Credential,
    ) -> Result<read::Success<B>, read::Fail>;

    /// [`nfs_mamont_protocol::v3::fs_info::Success::read_dir_pref`].
    async fn read_dir(
        &self,
        args: read_dir::Args,
        cred: &Credential,
    ) -> Result<read_dir::Success, read_dir::Fail>;

    /// information about each.
    async fn read_dir_plus(
        &self,
        args: read_dir_plus::Args,
        cred: &Credential,
    ) -> Result<read_dir_plus::Success, read_dir_plus::Fail>;

    /// [`nfs_mamont_protocol::Type::Symlink`].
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

    /// `rename` should perform no action and return [`rename::Success`].
    async fn rename(
        &self,
        args: rename::Args,
        cred: &Credential,
    ) -> Result<rename::Success, rename::Fail>;

    /// the error, [`nfs_mamont_protocol::Error::Exist`].
    async fn rm_dir(
        &self,
        args: rm_dir::Args,
        cred: &Credential,
    ) -> Result<rm_dir::Success, rm_dir::Fail>;

    ///   can be represented in 32 bit.
    async fn set_attr(
        &self,
        args: set_attr::Args,
        cred: &Credential,
    ) -> Result<set_attr::Success, set_attr::Fail>;

    /// return incorrect data.
    async fn symlink(
        &self,
        args: symlink::Args,
        cred: &Credential,
    ) -> Result<symlink::Success, symlink::Fail>;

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
    GetAttr(
        std::result::Result<
            nfs_mamont_protocol::v3::get_attr::Success,
            nfs_mamont_protocol::v3::get_attr::Fail,
        >,
    ),
    SetAttr(
        std::result::Result<
            nfs_mamont_protocol::v3::set_attr::Success,
            nfs_mamont_protocol::v3::set_attr::Fail,
        >,
    ),
    LookUp(
        std::result::Result<
            nfs_mamont_protocol::v3::lookup::Success,
            nfs_mamont_protocol::v3::lookup::Fail,
        >,
    ),
    Access(
        std::result::Result<
            nfs_mamont_protocol::v3::access::Success,
            nfs_mamont_protocol::v3::access::Fail,
        >,
    ),
    ReadLink(
        std::result::Result<
            nfs_mamont_protocol::v3::read_link::Success,
            nfs_mamont_protocol::v3::read_link::Fail,
        >,
    ),
    Read(
        std::result::Result<
            nfs_mamont_protocol::v3::read::Success<B>,
            nfs_mamont_protocol::v3::read::Fail,
        >,
    ),
    Write(
        std::result::Result<
            nfs_mamont_protocol::v3::write::Success,
            nfs_mamont_protocol::v3::write::Fail,
        >,
    ),
    Create(
        std::result::Result<
            nfs_mamont_protocol::v3::create::Success,
            nfs_mamont_protocol::v3::create::Fail,
        >,
    ),
    MkDir(
        std::result::Result<
            nfs_mamont_protocol::v3::mk_dir::Success,
            nfs_mamont_protocol::v3::mk_dir::Fail,
        >,
    ),
    SymLink(
        std::result::Result<
            nfs_mamont_protocol::v3::symlink::Success,
            nfs_mamont_protocol::v3::symlink::Fail,
        >,
    ),
    MkNod(
        std::result::Result<
            nfs_mamont_protocol::v3::mk_node::Success,
            nfs_mamont_protocol::v3::mk_node::Fail,
        >,
    ),
    Remove(
        std::result::Result<
            nfs_mamont_protocol::v3::remove::Success,
            nfs_mamont_protocol::v3::remove::Fail,
        >,
    ),
    RmDir(
        std::result::Result<
            nfs_mamont_protocol::v3::rm_dir::Success,
            nfs_mamont_protocol::v3::rm_dir::Fail,
        >,
    ),
    Rename(
        std::result::Result<
            nfs_mamont_protocol::v3::rename::Success,
            nfs_mamont_protocol::v3::rename::Fail,
        >,
    ),
    Link(
        std::result::Result<
            nfs_mamont_protocol::v3::link::Success,
            nfs_mamont_protocol::v3::link::Fail,
        >,
    ),
    ReadDir(
        std::result::Result<
            nfs_mamont_protocol::v3::read_dir::Success,
            nfs_mamont_protocol::v3::read_dir::Fail,
        >,
    ),
    ReadDirPlus(
        std::result::Result<
            nfs_mamont_protocol::v3::read_dir_plus::Success,
            nfs_mamont_protocol::v3::read_dir_plus::Fail,
        >,
    ),
    FsStat(
        std::result::Result<
            nfs_mamont_protocol::v3::fs_stat::Success,
            nfs_mamont_protocol::v3::fs_stat::Fail,
        >,
    ),
    FsInfo(
        std::result::Result<
            nfs_mamont_protocol::v3::fs_info::Success,
            nfs_mamont_protocol::v3::fs_info::Fail,
        >,
    ),
    PathConf(
        std::result::Result<
            nfs_mamont_protocol::v3::path_conf::Success,
            nfs_mamont_protocol::v3::path_conf::Fail,
        >,
    ),
    Commit(
        std::result::Result<
            nfs_mamont_protocol::v3::commit::Success,
            nfs_mamont_protocol::v3::commit::Fail,
        >,
    ),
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
