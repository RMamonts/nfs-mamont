use std::net::SocketAddr;
use std::sync::Arc;

use crate::auth::Credential;
use crate::connection_id::ConnectionId;
use crate::lock_manager::manager::LockManager;
use crate::lock_manager::store::by_file_and_owner::ByFileAndOwnerStore;
use crate::nlm::cookie::Cookie;
use crate::nlm::lock::Nlm4Lock;
use crate::nlm::procedures::cancel::Nlm4CancelArgs;
use crate::nlm::procedures::lock::Nlm4LockArgs;
use crate::nlm::procedures::test::Nlm4TestArgs;
use crate::nlm::procedures::unlock::Nlm4UnlockArgs;
use crate::nlm::{Name, OpaqueHandle};
use crate::nlm_handler::owner::NlmOwner;
use crate::nlm_handler::NlmHandler;
use crate::vfs::nfsv3;

pub(super) type TestHandler =
    NlmHandler<LockManager<ByFileAndOwnerStore<nfsv3::file::Handle, NlmOwner>>>;

pub(super) fn make_handler() -> TestHandler {
    NlmHandler::new(Arc::new(LockManager::new(ByFileAndOwnerStore::new())))
}

pub(super) fn connection_id(client: u8, port: u16) -> ConnectionId {
    ConnectionId::new(SocketAddr::from(([127, 0, 0, client], port)))
}

pub(super) fn cred() -> Credential {
    Credential::None
}

pub(super) fn file_handle(id: u8) -> nfsv3::file::Handle {
    nfsv3::file::Handle::from_bytes([id; 10])
}

pub(super) fn opaque_handle(bytes: &[u8]) -> OpaqueHandle {
    OpaqueHandle::new(bytes.to_vec()).unwrap()
}

pub(super) fn nlm_lock(
    file_id: u8,
    caller: &str,
    oh: &[u8],
    svid: i32,
    offset: u64,
    length: u64,
) -> Nlm4Lock {
    Nlm4Lock {
        caller_name: Name::new(caller.to_string()).unwrap(),
        file_handle: file_handle(file_id),
        opaque_handle: opaque_handle(oh),
        system_identifier: svid,
        lock_offset: offset,
        lock_length: length,
    }
}

pub(super) fn test_args(cookie: u64, exclusive: bool, lock: Nlm4Lock) -> Nlm4TestArgs {
    Nlm4TestArgs { cookie: Cookie::new(cookie), exclusive, lock }
}

pub(super) fn lock_args(cookie: u64, exclusive: bool, lock: Nlm4Lock) -> Nlm4LockArgs {
    Nlm4LockArgs {
        cookie: Cookie::new(cookie),
        block: false,
        exclusive,
        lock,
        reclaim: false,
        state: 0,
    }
}

pub(super) fn unlock_args(cookie: u64, lock: Nlm4Lock) -> Nlm4UnlockArgs {
    Nlm4UnlockArgs { cookie: Cookie::new(cookie), lock }
}

pub(super) fn cancel_args(cookie: u64, lock: Nlm4Lock) -> Nlm4CancelArgs {
    Nlm4CancelArgs { cookie: Cookie::new(cookie), block: true, exclusive: true, lock }
}
