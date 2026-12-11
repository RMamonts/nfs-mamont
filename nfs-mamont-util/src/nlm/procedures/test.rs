use nfs_mamont::auth::Credential;
use nfs_mamont::connection_id::ConnectionId;
use nfs_mamont::nlm::procedures::test::{Nlm4TestArgs, Nlm4TestReply, Nlm4TestRes, Test};
use nfs_mamont::nlm::Nlm4Stats;

use crate::nlm::lock_types::ActiveLock;
use crate::nlm::NlmService;

impl Test for NlmService {
    async fn test(
        &self,
        args: Nlm4TestArgs,
        _connection_id: ConnectionId,
        _cred: &Credential,
    ) -> Nlm4TestRes {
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
}
