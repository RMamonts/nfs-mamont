//! Server-side state and handlers for the NLM v4 RPC program.
//!
//! This module provides an in-memory lock manager that tracks active locks
//! grouped by file handle. The registry supports shared/exclusive semantics
//! and range-based conflict detection.

mod lock_registry;
mod lock_types;
mod range_ops;

#[cfg(test)]
mod tests;

use nfs_mamont::auth::Credential;
use nfs_mamont::nlm::Nlm;
use nfs_mamont_protocol::nlm::types::procedures::cancel::{Nlm4CancelArgs, Nlm4CancelRes};
use nfs_mamont_protocol::nlm::types::procedures::lock::{Nlm4LockArgs, Nlm4LockRes};
use nfs_mamont_protocol::nlm::types::procedures::test::{Nlm4TestArgs, Nlm4TestReply, Nlm4TestRes};
use nfs_mamont_protocol::nlm::types::procedures::unlock::{Nlm4UnlockArgs, Nlm4UnlockRes};
use nfs_mamont_protocol::nlm::types::Nlm4Stats;

use crate::nlm::lock_registry::LockRegistry;
use crate::nlm::lock_types::{ActiveLock, PendingLock};

/// In-memory state backing the NLM v4 service implementation.
///
/// Holds a lock registry protected by a read-write lock so that
/// multiple `TEST` (read-only) requests can proceed concurrently
/// while `LOCK`/`UNLOCK`/`CANCEL` (write) requests are serialised.
pub struct NlmService {
    /// Active locks grouped by file handle.
    locks: tokio::sync::RwLock<LockRegistry>,
}

impl Default for NlmService {
    /// Creates an empty [`NlmService`] with no locks registered.
    fn default() -> Self {
        NlmService { locks: tokio::sync::RwLock::new(LockRegistry::new()) }
    }
}

impl NlmService {
    /// Creates an empty [`NlmService`].
    pub fn new() -> Self {
        Self::default()
    }
}

impl Nlm for NlmService {
    async fn lock(&self, args: Nlm4LockArgs, _cred: &Credential) -> Nlm4LockRes {
        let mut registry = self.locks.write().await;

        let new_lock = PendingLock {
            caller_name: args.lock.caller_name.into_inner(),
            system_identifier: args.lock.system_identifier,
            exclusive: args.exclusive,
            offset: args.lock.lock_offset,
            length: args.lock.lock_length,
            opaque_handle: args.lock.opaque_handle,
            cookie: args.cookie,
        };

        let fh = args.lock.file_handle;
        let new_active_lock = ActiveLock::from(&new_lock);
        if args.reclaim || registry.find_conflict(&fh, &new_active_lock).is_none() {
            if registry.push_or_replace(fh, new_active_lock).is_err() {
                return Nlm4LockRes { cookie: args.cookie, stat: Nlm4Stats::Failed };
            }

            return Nlm4LockRes { cookie: args.cookie, stat: Nlm4Stats::Granted };
        }

        if !args.block {
            return Nlm4LockRes { cookie: args.cookie, stat: Nlm4Stats::Denied };
        }

        registry.pending.entry(fh).or_default().push(new_lock);

        Nlm4LockRes { cookie: args.cookie, stat: Nlm4Stats::Blocked }
    }

    async fn unlock(&self, args: Nlm4UnlockArgs, _cred: &Credential) -> Nlm4UnlockRes {
        let mut registry = self.locks.write().await;

        let fh = args.lock.file_handle;
        if registry
            .remove_by_owner(
                &fh,
                args.lock.caller_name.as_str(),
                args.lock.system_identifier,
                args.lock.lock_offset,
                args.lock.lock_length,
            )
            .is_err()
        {
            return Nlm4UnlockRes { cookie: args.cookie, stat: Nlm4Stats::Failed };
        }
        // TODO: Add client notification logic (#267).
        if registry.grant_pending(&fh).is_err() {
            return Nlm4UnlockRes { cookie: args.cookie, stat: Nlm4Stats::Failed };
        }

        Nlm4UnlockRes { cookie: args.cookie, stat: Nlm4Stats::Granted }
    }

    async fn test(&self, args: Nlm4TestArgs, _cred: &Credential) -> Nlm4TestRes {
        let registry = self.locks.read().await;

        let request = ActiveLock {
            caller_name: args.lock.caller_name.into_inner(),
            system_identifier: args.lock.system_identifier,
            exclusive: args.exclusive,
            offset: args.lock.lock_offset,
            length: args.lock.lock_length,
            opaque_handle: args.lock.opaque_handle,
        };

        let fh = args.lock.file_handle;
        match registry.find_conflict(&fh, &request) {
            Some(holder) => Nlm4TestRes {
                cookie: args.cookie,
                test_stat: Nlm4TestReply { stat: Nlm4Stats::Denied, holder: Some(holder) },
            },
            None => Nlm4TestRes {
                cookie: args.cookie,
                test_stat: Nlm4TestReply { stat: Nlm4Stats::Granted, holder: None },
            },
        }
    }

    async fn cancel(&self, args: Nlm4CancelArgs, _cred: &Credential) -> Nlm4CancelRes {
        let target = PendingLock {
            caller_name: args.lock.caller_name.into_inner(),
            system_identifier: args.lock.system_identifier,
            exclusive: args.exclusive,
            offset: args.lock.lock_offset,
            length: args.lock.lock_length,
            opaque_handle: args.lock.opaque_handle,
            cookie: args.cookie,
        };

        let mut registry = self.locks.write().await;

        let fh = args.lock.file_handle;
        if registry.remove_pending(&fh, &target) {
            return Nlm4CancelRes { cookie: args.cookie, stat: Nlm4Stats::Granted };
        }

        let request_as_active: ActiveLock = (&target).into();
        if registry.has_active_lock(&fh, &request_as_active) {
            return Nlm4CancelRes { cookie: args.cookie, stat: Nlm4Stats::Granted };
        }

        Nlm4CancelRes { cookie: args.cookie, stat: Nlm4Stats::Denied }
    }
}
