use std::collections::{HashMap, HashSet};

use tokio::sync::RwLock;

use crate::lock_manager::{LockMode, ObjectId, OffsetRange, OwnerKey};

/// Concurrent in-memory byte-range lock manager shared across protocol adapters.
#[derive(Debug, Default)]
pub struct LockManager {
    state: RwLock<LockState>,
}

#[derive(Debug, Default)]
struct LockState {
    by_file: HashMap<ObjectId, Vec<ActiveLock>>,
    files_by_owner: HashMap<OwnerKey, HashSet<ObjectId>>,
}

/// Active byte-range lock entry stored for a single file system object.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ActiveLock {
    /// Owner holding this byte-range lock.
    owner: OwnerKey,
    /// Locked byte range.
    range: OffsetRange,
    /// Lock mode (`Shared` or `Exclusive`).
    mode: LockMode,
}
