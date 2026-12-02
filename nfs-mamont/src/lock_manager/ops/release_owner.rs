use crate::lock_manager::types::LockResult;

/// Protocol-independent interface for releasing all locks held by a given owner.
#[trait_variant::make(Send)]
pub trait ReleaseOwner<Owner> {
    /// Releases all active byte-range locks belonging to `owner` across all objects.
    async fn release_owner(&mut self, owner: &Owner) -> LockResult<()>;
}
