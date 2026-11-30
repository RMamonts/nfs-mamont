use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use tokio::sync::RwLock;

use crate::lock_manager::{LockMode, OffsetRange};

/// A lock manager parameterized by the object's (`Object`) and owner's (`Owner`) key types.
#[derive(Debug)]
pub struct LockManager<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    state: RwLock<LockState<Object, Owner>>,
}

/// The internal state of the locks: the index for the object and the reverse index for the owner.
#[derive(Debug)]
struct LockState<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    by_file: HashMap<Object, Vec<ActiveLock<Owner>>>,
    files_by_owner: HashMap<Owner, HashSet<Object>>,
}

impl<Object, Owner> Default for LockState<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    fn default() -> Self {
        Self { by_file: HashMap::new(), files_by_owner: HashMap::new() }
    }
}

/// Active byte-range lock entry stored for a single file system object.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ActiveLock<Owner> {
    /// Owner holding this byte-range lock.
    owner: Owner,
    /// Locked byte range.
    range: OffsetRange,
    /// Lock mode (`Shared` or `Exclusive`).
    mode: LockMode,
}
