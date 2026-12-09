use nfs_mamont::auth::Credential;
use nfs_mamont::connection_id::ConnectionId;
use nfs_mamont::nlm::procedures::cancel::{Cancel, Nlm4CancelArgs, Nlm4CancelRes};
use nfs_mamont::nlm::Nlm4Stats;

use crate::nlm::lock_types::{ActiveLock, PendingLock};
use crate::nlm::NlmService;

impl Cancel for NlmService {
    async fn cancel(
        &self,
        args: Nlm4CancelArgs,
        _connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4CancelRes {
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
