//! Protocol-independent byte-range lock management primitives and operation contracts.

pub mod manager;
pub mod offset_range;
pub mod ops;
pub mod store;
pub mod types;

pub use offset_range::OffsetRange;
pub use types::{AcquireOutcome, LockConflict, LockMode};
