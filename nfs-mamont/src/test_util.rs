//! Test doubles shared by the unit tests of the crate: a thin [`Buffer`], an
//! [`Allocator`] handing out fresh buffers and `Vfs`, `Mount` and `Nlm` stubs
//! that are never called.

use std::num::NonZeroUsize;

use nfs_mamont_protocol::mount::types::{dump, export, mnt, umnt};
use nfs_mamont_protocol::nlm::types::procedures::{cancel, lock, test, unlock};
use nfs_mamont_protocol::v3::types::{
    access, commit, create, fs_info, fs_stat, get_attr, link, lookup, mk_dir, mk_node, path_conf,
    read, read_dir, read_dir_plus, read_link, remove, rename, rm_dir, set_attr, symlink, write,
};
use nfs_mamont_protocol::Buffer;

use crate::allocator::Allocator;
use crate::connection_id::ConnectionId;
use crate::mount::Mount;
use crate::nlm::Nlm;
use crate::rpc::auth::Credential;
use crate::vfs::v3::Vfs;

/// Allocator memory a test buffer holds per started unit, like a pool of whole buffers.
const UNIT: usize = 2048;

/// Test buffer of a `Vec` of bytes.
pub struct TestBuffer(Vec<u8>);

impl Buffer for TestBuffer {
    fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_ {
        std::iter::once(&self.0[..])
    }

    fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_ {
        std::iter::once(&mut self.0[..])
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn footprint(&self) -> usize {
        self.0.len().div_ceil(UNIT) * UNIT
    }

    fn empty() -> Self {
        TestBuffer(Vec::new())
    }
}

/// Test allocator handing out fresh [`TestBuffer`]s.
pub struct TestAllocator;

impl Allocator for TestAllocator {
    type Buffer = TestBuffer;

    async fn allocate(&self, size: NonZeroUsize) -> Option<TestBuffer> {
        Some(TestBuffer(vec![0; size.get()]))
    }

    fn capacity(&self) -> NonZeroUsize {
        NonZeroUsize::new(1 << 20).unwrap()
    }
}

/// A `Vfs` the tests never call: no request is run through the server.
pub struct NullVfs;

impl Vfs<TestBuffer> for NullVfs {
    async fn access(
        &self,
        _args: access::Args,
        _cred: &Credential,
    ) -> Result<access::Success, access::Fail> {
        unimplemented!()
    }
    async fn commit(
        &self,
        _args: commit::Args,
        _cred: &Credential,
    ) -> Result<commit::Success, commit::Fail> {
        unimplemented!()
    }
    async fn create(
        &self,
        _args: create::Args,
        _cred: &Credential,
    ) -> Result<create::Success, create::Fail> {
        unimplemented!()
    }
    async fn fs_info(
        &self,
        _args: fs_info::Args,
        _cred: &Credential,
    ) -> Result<fs_info::Success, fs_info::Fail> {
        unimplemented!()
    }
    async fn fs_stat(
        &self,
        _args: fs_stat::Args,
        _cred: &Credential,
    ) -> Result<fs_stat::Success, fs_stat::Fail> {
        unimplemented!()
    }
    async fn get_attr(
        &self,
        _args: get_attr::Args,
        _cred: &Credential,
    ) -> Result<get_attr::Success, get_attr::Fail> {
        unimplemented!()
    }
    async fn link(
        &self,
        _args: link::Args,
        _cred: &Credential,
    ) -> Result<link::Success, link::Fail> {
        unimplemented!()
    }
    async fn lookup(
        &self,
        _args: lookup::Args,
        _cred: &Credential,
    ) -> Result<lookup::Success, lookup::Fail> {
        unimplemented!()
    }
    async fn mk_dir(
        &self,
        _args: mk_dir::Args,
        _cred: &Credential,
    ) -> Result<mk_dir::Success, mk_dir::Fail> {
        unimplemented!()
    }
    async fn mk_node(
        &self,
        _args: mk_node::Args,
        _cred: &Credential,
    ) -> Result<mk_node::Success, mk_node::Fail> {
        unimplemented!()
    }
    async fn path_conf(
        &self,
        _args: path_conf::Args,
        _cred: &Credential,
    ) -> Result<path_conf::Success, path_conf::Fail> {
        unimplemented!()
    }
    async fn read(
        &self,
        _args: read::Args,
        _data: TestBuffer,
        _cred: &Credential,
    ) -> Result<read::Success<TestBuffer>, read::Fail> {
        unimplemented!()
    }
    async fn read_dir(
        &self,
        _args: read_dir::Args,
        _cred: &Credential,
    ) -> Result<read_dir::Success, read_dir::Fail> {
        unimplemented!()
    }
    async fn read_dir_plus(
        &self,
        _args: read_dir_plus::Args,
        _cred: &Credential,
    ) -> Result<read_dir_plus::Success, read_dir_plus::Fail> {
        unimplemented!()
    }
    async fn read_link(
        &self,
        _args: read_link::Args,
        _cred: &Credential,
    ) -> Result<read_link::Success, read_link::Fail> {
        unimplemented!()
    }
    async fn remove(
        &self,
        _args: remove::Args,
        _cred: &Credential,
    ) -> Result<remove::Success, remove::Fail> {
        unimplemented!()
    }
    async fn rename(
        &self,
        _args: rename::Args,
        _cred: &Credential,
    ) -> Result<rename::Success, rename::Fail> {
        unimplemented!()
    }
    async fn rm_dir(
        &self,
        _args: rm_dir::Args,
        _cred: &Credential,
    ) -> Result<rm_dir::Success, rm_dir::Fail> {
        unimplemented!()
    }
    async fn set_attr(
        &self,
        _args: set_attr::Args,
        _cred: &Credential,
    ) -> Result<set_attr::Success, set_attr::Fail> {
        unimplemented!()
    }
    async fn symlink(
        &self,
        _args: symlink::Args,
        _cred: &Credential,
    ) -> Result<symlink::Success, symlink::Fail> {
        unimplemented!()
    }
    async fn write(
        &self,
        _args: write::Args<TestBuffer>,
        _cred: &Credential,
    ) -> Result<write::Success, write::Fail> {
        unimplemented!()
    }
}

/// A `Mount` the tests never call: no request is run through the server.
pub struct NullMount;

impl Mount for NullMount {
    async fn mnt(
        &self,
        _args: mnt::Args,
        _connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Result<mnt::Success, mnt::Fail> {
        unimplemented!()
    }
    async fn umnt(&self, _args: umnt::Args, _connection_id: ConnectionId, _cred: &Credential) {
        unimplemented!()
    }
    async fn umntall(&self, _connection_id: ConnectionId, _cred: &Credential) {
        unimplemented!()
    }
    async fn export(&self, _cred: &Credential) -> export::Success {
        unimplemented!()
    }
    async fn dump(&self, _cred: &Credential) -> dump::Success {
        unimplemented!()
    }
}

/// An `Nlm` the tests never call: no request is run through the server.
pub struct NullNlm;

impl Nlm for NullNlm {
    async fn lock(&self, _args: lock::Nlm4LockArgs, _cred: &Credential) -> lock::Nlm4LockRes {
        unimplemented!()
    }
    async fn unlock(
        &self,
        _args: unlock::Nlm4UnlockArgs,
        _cred: &Credential,
    ) -> unlock::Nlm4UnlockRes {
        unimplemented!()
    }
    async fn test(&self, _args: test::Nlm4TestArgs, _cred: &Credential) -> test::Nlm4TestRes {
        unimplemented!()
    }
    async fn cancel(
        &self,
        _args: cancel::Nlm4CancelArgs,
        _cred: &Credential,
    ) -> cancel::Nlm4CancelRes {
        unimplemented!()
    }
}
