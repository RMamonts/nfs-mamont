use nfs_mamont::auth::Credential;
use nfs_mamont::connection_id::ConnectionId;
use nfs_mamont::nlm::procedures::unlock::{Nlm4UnlockArgs, Nlm4UnlockRes, Unlock};
use nfs_mamont::nlm::Nlm4Stats;

use crate::nlm::NlmService;

impl Unlock for NlmService {
    async fn unlock(
        &self,
        args: Nlm4UnlockArgs,
        _connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4UnlockRes {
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
}
