use crate::lock_manager::lock_owner::OwnerKey;

/// Protocol-independent interface for releasing all locks held by a given owner.
pub trait ReleaseOwner {
    /// Error type returned when releasing locks for the owner fails.
    type Error;

    /// Releases all active byte-range locks belonging to `owner` across all objects.
    fn release_owner(&mut self, owner: &OwnerKey) -> Result<(), Self::Error>;
}
