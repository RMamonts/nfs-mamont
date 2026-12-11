use std::sync::Arc;

use crate::auth::Credential;
use crate::connection_id::ConnectionId;
use crate::lock_manager::ops::acquire::{AcquireLock, AcquireLockRequest, AcquireResult};
use crate::lock_manager::ops::test::{TestLock, TestLockRequest, TestResult};
use crate::lock_manager::ops::unlock::{UnlockLock, UnlockLockRequest};
use crate::nlm::procedures::cancel::{Cancel, Nlm4CancelArgs, Nlm4CancelRes};
use crate::nlm::procedures::lock::{Lock, Nlm4LockArgs, Nlm4LockRes};
use crate::nlm::procedures::test::{Nlm4TestArgs, Nlm4TestReply, Nlm4TestRes, Test};
use crate::nlm::procedures::unlock::{Nlm4UnlockArgs, Nlm4UnlockRes, Unlock};
use crate::nlm::Nlm4Stats;
use crate::nlm_handler::convert::{conflict_to_holder, lock_mode_from_exclusive, parse_nlm_lock};
use crate::nlm_handler::owner::NlmOwner;
use crate::vfs::nfsv3;

mod convert;
mod owner;
#[cfg(test)]
mod tests;

/// NLMv4 protocol handler implementing [`Test`], [`Lock`], [`Unlock`], and [`Cancel`]
/// over a lock manager `M`.
///
/// Translates NLMv4 wire arguments into `lock_manager` domain operations, identifies
/// lock owners via [`NlmOwner`], and maps domain results back to [`Nlm4Stats`] replies.
pub struct NlmHandler<M> {
    manager: Arc<M>,
}

impl<M> NlmHandler<M> {
    /// Creates a new NLMv4 handler backed by `manager`.
    pub fn new(manager: Arc<M>) -> Self {
        Self { manager }
    }
}

impl<M> Test for NlmHandler<M>
where
    M: TestLock<nfsv3::file::Handle, NlmOwner> + Send + Sync,
{
    async fn test(
        &self,
        args: Nlm4TestArgs,
        connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4TestRes {
        let cookie = args.cookie;
        let lock = match parse_nlm_lock(args.lock, connection_id) {
            Ok(lock) => lock,
            Err(stat) => {
                return Nlm4TestRes { cookie, test_stat: Nlm4TestReply { stat, holder: None } }
            }
        };

        let request = TestLockRequest {
            object: &lock.object,
            owner: &lock.owner,
            range: lock.range,
            mode: lock_mode_from_exclusive(args.exclusive),
        };

        match self.manager.test(request).await {
            TestResult::Available => Nlm4TestRes {
                cookie,
                test_stat: Nlm4TestReply { stat: Nlm4Stats::Granted, holder: None },
            },
            TestResult::Conflict(conflict) => Nlm4TestRes {
                cookie,
                test_stat: Nlm4TestReply {
                    stat: Nlm4Stats::Denied,
                    holder: Some(conflict_to_holder(conflict)),
                },
            },
        }
    }
}

impl<M> Lock for NlmHandler<M>
where
    M: AcquireLock<nfsv3::file::Handle, NlmOwner> + Send + Sync,
{
    async fn lock(
        &self,
        args: Nlm4LockArgs,
        connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4LockRes {
        let Nlm4LockArgs {
            cookie,
            // TODO: Blocking lock wait queue and `NLM4_GRANTED` callbacks will be added in a follow-up PR.
            block: _,
            exclusive,
            lock,
            // TODO: Grace-period lock reclamation and NSM client state tracking will be handled with NSM.
            reclaim: _,
            state: _,
        } = args;

        let lock = match parse_nlm_lock(lock, connection_id) {
            Ok(lock) => lock,
            Err(stat) => return Nlm4LockRes { cookie, stat },
        };

        let request = AcquireLockRequest {
            object: &lock.object,
            owner: &lock.owner,
            range: lock.range,
            mode: lock_mode_from_exclusive(exclusive),
        };

        match self.manager.acquire(request).await {
            AcquireResult::Granted => Nlm4LockRes { cookie, stat: Nlm4Stats::Granted },
            AcquireResult::Denied(_) => Nlm4LockRes { cookie, stat: Nlm4Stats::Denied },
        }
    }
}

impl<M> Unlock for NlmHandler<M>
where
    M: UnlockLock<nfsv3::file::Handle, NlmOwner> + Send + Sync,
{
    async fn unlock(
        &self,
        args: Nlm4UnlockArgs,
        connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4UnlockRes {
        let cookie = args.cookie;
        let lock = match parse_nlm_lock(args.lock, connection_id) {
            Ok(lock) => lock,
            Err(stat) => return Nlm4UnlockRes { cookie, stat },
        };

        let request =
            UnlockLockRequest { object: &lock.object, owner: &lock.owner, range: lock.range };

        self.manager.unlock(request).await;

        Nlm4UnlockRes { cookie, stat: Nlm4Stats::Granted }
    }
}

impl<M> Cancel for NlmHandler<M>
where
    M: Send + Sync,
{
    async fn cancel(
        &self,
        args: Nlm4CancelArgs,
        connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4CancelRes {
        let Nlm4CancelArgs {
            cookie,
            // TODO: Wait queue for blocking lock requests is not implemented yet, so there are no
            // pending requests to match by `block`, `exclusive`, or parsed lock identity.
            block: _,
            exclusive: _,
            lock,
        } = args;

        if let Err(stat) = parse_nlm_lock(lock, connection_id) {
            return Nlm4CancelRes { cookie, stat };
        }

        Nlm4CancelRes { cookie, stat: Nlm4Stats::Denied }
    }
}
