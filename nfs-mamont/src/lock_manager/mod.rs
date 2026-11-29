//! Protocol-independent byte-range lock management primitives and operation contracts.

pub mod file_id;
pub mod lock_owner;
pub mod offset_range;
pub mod ops;
pub mod types;
pub mod store;

pub use file_id::{FsId, ObjectId};
pub use lock_owner::{OwnerKey, ToOwnerKey};
pub use offset_range::{OffsetRange, RangeError};
pub use ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult, ClaimKind};
pub use ops::release_owner::ReleaseOwner;
pub use ops::test::{TestLock, TestLockRequest, TestResult};
pub use ops::unlock::{UnlockLock, UnlockLockRequest};
pub use types::{LockConflict, LockMode};