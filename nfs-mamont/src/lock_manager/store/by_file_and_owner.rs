use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::lock_manager::store::{ActiveLock, LockStore};
use crate::lock_manager::types::LockResult;

/// In-memory lock store indexed by both object and owner for fast per-file and
/// per-owner (`release_owner`) lookups.
#[derive(Debug)]
pub struct ByFileAndOwnerStore<Object, Owner> {
    by_file: HashMap<Object, Vec<ActiveLock<Owner>>>,
    files_by_owner: HashMap<Owner, HashSet<Object>>,
}

impl<Object, Owner> Default for ByFileAndOwnerStore<Object, Owner> {
    fn default() -> Self {
        Self {
            by_file: HashMap::new(),
            files_by_owner: HashMap::new(),
        }
    }
}

impl<Object, Owner> ByFileAndOwnerStore<Object, Owner> {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<Object, Owner> LockStore for ByFileAndOwnerStore<Object, Owner>
where
    Object: Eq + Hash + Clone,
    Owner: Eq + Hash + Clone,
{
    type Object = Object;
    type Owner = Owner;

    fn locks_for_object(&self, _object: &Self::Object) -> LockResult<Vec<ActiveLock<Self::Owner>>> {
        todo!()
    }

    fn replace_object_locks(
        &mut self,
        _object: &Self::Object,
        _locks: Vec<ActiveLock<Self::Owner>>,
    ) -> LockResult<()> {
        todo!()
    }

    fn remove_owner(&mut self, _owner: &Self::Owner) -> LockResult<()> {
        todo!()
    }
}