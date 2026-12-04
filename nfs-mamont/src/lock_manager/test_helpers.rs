use super::store::active_lock::ActiveLock;
use super::{LockMode, OffsetRange};

pub(super) fn lock(
    owner: &'static str,
    start: u64,
    end: u64,
    mode: LockMode,
) -> ActiveLock<&'static str> {
    ActiveLock {
        owner,
        range: OffsetRange::bounded(start, end).unwrap(),
        mode,
    }
}

pub(super) fn unbounded_lock(
    owner: &'static str,
    start: u64,
    mode: LockMode,
) -> ActiveLock<&'static str> {
    ActiveLock {
        owner,
        range: OffsetRange::from(start),
        mode,
    }
}