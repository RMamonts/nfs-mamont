//! Pure conversions between NLMv4 protocol types and `lock_manager` domain types.

use crate::connection_id::ConnectionId;
use crate::lock_manager::offset_range::RangeError;
use crate::lock_manager::{LockConflict, LockMode, OffsetRange};
use crate::nlm::holder::Nlm4Holder;
use crate::nlm::lock::Nlm4Lock;
use crate::nlm::Nlm4Stats;
use crate::nlm_handler::owner::NlmOwner;
use crate::vfs::nfsv3;

/// Unpacked domain representation of an [`Nlm4Lock`].
#[derive(Debug, PartialEq, Eq)]
pub struct ParsedNlmLock {
    /// Target file handle.
    pub object: nfsv3::file::Handle,
    /// Lock owner extracted from the request and connection context.
    pub owner: NlmOwner,
    /// Validated byte range for the lock operation.
    pub range: OffsetRange,
}

/// Converts an [`Nlm4Lock`] and its [`ConnectionId`] into `lock_manager` domain types
/// without cloning owned fields.
///
/// # Errors
///
/// Returns [`Nlm4Stats::Fbig`] if `lock_offset + lock_length` overflows `u64`,
/// or [`Nlm4Stats::Failed`] if the range is otherwise invalid.
pub fn parse_nlm_lock(
    lock: Nlm4Lock,
    connection_id: ConnectionId,
) -> Result<ParsedNlmLock, Nlm4Stats> {
    let range = to_offset_range(lock.lock_offset, lock.lock_length)?;
    let owner = NlmOwner {
        client_id: connection_id.client_id(),
        caller_name: lock.caller_name,
        opaque_handle: lock.opaque_handle,
        system_identifier: lock.system_identifier,
    };

    Ok(ParsedNlmLock { object: lock.file_handle, owner, range })
}

/// Converts NLMv4 `(offset, length)` into an [`OffsetRange`].
///
/// Per NLMv4 specification, `length == 0` represents a range extending to EOF
/// (no upper bound).
///
/// # Errors
///
/// Returns [`Nlm4Stats::Fbig`] if `offset + length` overflows `u64`,
/// or [`Nlm4Stats::Failed`] if the range cannot be constructed.
pub fn to_offset_range(offset: u64, length: u64) -> Result<OffsetRange, Nlm4Stats> {
    if length == 0 {
        return Ok(OffsetRange::from_start(offset));
    }

    match OffsetRange::from_offset_len(offset, length) {
        Ok(range) => Ok(range),
        Err(RangeError::Overflow) => Err(Nlm4Stats::Fbig),
        Err(_) => Err(Nlm4Stats::Failed),
    }
}

/// Converts an [`OffsetRange`] back into NLMv4 `(lock_offset, lock_length)`.
///
/// An unbounded upper limit is encoded as `lock_length = 0`.
pub fn to_nlm_range(range: OffsetRange) -> (u64, u64) {
    let (offset, length) = range.start_and_length();
    (offset, length.unwrap_or(0))
}

/// Converts the NLMv4 `exclusive` boolean flag into [`LockMode`].
pub fn lock_mode_from_exclusive(exclusive: bool) -> LockMode {
    if exclusive {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    }
}

/// Converts [`LockMode`] into the NLMv4 `exclusive` boolean flag.
///
/// Returns `true` for [`LockMode::Exclusive`] and `false` for [`LockMode::Shared`].
pub fn exclusive_from_lock_mode(mode: LockMode) -> bool {
    match mode {
        LockMode::Exclusive => true,
        LockMode::Shared => false,
    }
}

/// Converts a domain [`LockConflict`] into an [`Nlm4Holder`] for `NLM4_TEST` replies.
pub fn conflict_to_holder(lock_conflict: LockConflict<NlmOwner>) -> Nlm4Holder {
    let exclusive = exclusive_from_lock_mode(lock_conflict.mode);
    let (lock_offset, lock_length) = to_nlm_range(lock_conflict.range);

    Nlm4Holder {
        exclusive,
        system_identifier: lock_conflict.owner.system_identifier,
        opaque_handle: lock_conflict.owner.opaque_handle,
        lock_offset,
        lock_length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection_id::ClientId;
    use crate::nlm::{Name, OpaqueHandle};

    fn make_owner(client: u8, caller: &str, oh: &[u8], svid: i32) -> NlmOwner {
        NlmOwner {
            client_id: ClientId::for_test(client),
            caller_name: Name::new(caller.to_string()).unwrap(),
            opaque_handle: OpaqueHandle::new(oh.to_vec()).unwrap(),
            system_identifier: svid,
        }
    }

    #[test]
    fn to_offset_range_returns_unbounded_for_zero_len() {
        assert_eq!(OffsetRange::from_start(0), to_offset_range(0, 0).unwrap());
        assert_eq!(OffsetRange::from_start(42), to_offset_range(42, 0).unwrap());
    }

    #[test]
    fn to_offset_range_returns_bounded_for_valid_offset_and_len() {
        assert_eq!(OffsetRange::bounded(10, 15).unwrap(), to_offset_range(10, 5).unwrap());
        assert_eq!(
            OffsetRange::bounded(0, u64::MAX).unwrap(),
            to_offset_range(0, u64::MAX).unwrap()
        );
    }

    #[test]
    fn to_offset_range_returns_fbig_on_overflow() {
        assert_eq!(Nlm4Stats::Fbig, to_offset_range(u64::MAX, 1).unwrap_err());
        assert_eq!(Nlm4Stats::Fbig, to_offset_range(u64::MAX, u64::MAX).unwrap_err());
    }

    #[test]
    fn to_nlm_range_encodes_unbounded_as_zero_length() {
        assert_eq!((0, 0), to_nlm_range(OffsetRange::from_start(0)));
        assert_eq!((10, 0), to_nlm_range(OffsetRange::from_start(10)));
    }

    #[test]
    fn to_nlm_range_encodes_bounded_as_offset_and_length() {
        assert_eq!((10, 15), to_nlm_range(OffsetRange::bounded(10, 25).unwrap()));
        assert_eq!((0, u64::MAX), to_nlm_range(OffsetRange::bounded(0, u64::MAX).unwrap()));
    }

    #[test]
    fn lock_mode_and_exclusive_roundtrip() {
        assert_eq!(LockMode::Exclusive, lock_mode_from_exclusive(true));
        assert_eq!(LockMode::Shared, lock_mode_from_exclusive(false));
        assert!(exclusive_from_lock_mode(LockMode::Exclusive));
        assert!(!exclusive_from_lock_mode(LockMode::Shared));
    }

    #[test]
    fn conflict_to_holder_maps_bounded_exclusive_conflict() {
        let conflict = LockConflict {
            owner: make_owner(1, "client-a", b"oh-1", 1234),
            mode: LockMode::Exclusive,
            range: OffsetRange::bounded(10, 30).unwrap(),
        };

        let holder = conflict_to_holder(conflict);

        assert!(holder.exclusive);
        assert_eq!(1234, holder.system_identifier);
        assert_eq!(OpaqueHandle::new(b"oh-1".to_vec()).unwrap(), holder.opaque_handle);
        assert_eq!(10, holder.lock_offset);
        assert_eq!(20, holder.lock_length);
    }

    #[test]
    fn conflict_to_holder_maps_unbounded_shared_conflict() {
        let conflict = LockConflict {
            owner: make_owner(2, "client-b", b"oh-2", 5678),
            mode: LockMode::Shared,
            range: OffsetRange::from_start(100),
        };

        let holder = conflict_to_holder(conflict);

        assert!(!holder.exclusive);
        assert_eq!(5678, holder.system_identifier);
        assert_eq!(OpaqueHandle::new(b"oh-2".to_vec()).unwrap(), holder.opaque_handle);
        assert_eq!(100, holder.lock_offset);
        assert_eq!(0, holder.lock_length);
    }
}
