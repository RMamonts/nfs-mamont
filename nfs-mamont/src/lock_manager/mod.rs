//! Protocol-independent byte-range lock management primitives and operation contracts.

pub mod manager;
mod object_locks;
pub mod offset_range;
pub mod ops;
pub mod store;
#[cfg(test)]
mod test_helpers;
#[cfg(test)]
mod tests;
pub mod types;

pub use offset_range::OffsetRange;
pub use types::{AcquireOutcome, LockConflict, LockMode};
