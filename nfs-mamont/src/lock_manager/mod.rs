pub mod offset_range;

use std::collections::HashMap;

use crate::connection_id::ConnectionId;
use crate::lock_manager::offset_range::OffsetRange;
use crate::nlm::cookie::Cookie;
use crate::vfs;

pub struct LockOwner {

}

pub struct LockSpec {
    file: vfs::file::Handle,
    owner: ConnectionId,
    range: OffsetRange,
    mode: LockMode,
}

pub trait LockRegistry {
    fn test(&self, lock: &LockSpec) -> Result<TestResult, LockError>;

    fn acquire(&mut self, request: &AcquireRequest) -> Result<AcquireResult, LockError>;

    fn unlock(&mut self, key: &LockKey) -> Result<StateChange, LockError>;

    fn reserve(&mut self, request: &ShareReservation) -> Result<ReservationId, LockError>;

    fn cancel_reservation(&mut self, id: ReservationId) -> Result<StateChange, LockError>;

    fn release_connection(&mut self, connection: ConnectionId) -> Result<StateChange, LockError>;
}

pub struct ResourceContext {
    pub id: LockId,
}

pub enum LockState {
    ActiveLocks,
    LocalWaiters,
    PendingCallbacks,
}

pub struct LockManager {
    LocksRegistry: HashMap<vfs::file::Handle, ResourceContext>,
}

pub struct LockId {
    owner: ConnectionId,
    cookie: Cookie,
}

enum LockMode {
    Shared,
    Exclusive,
}
