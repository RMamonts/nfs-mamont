//! Defines [`Allocator`] interface used to bound allocation of buffers
//! for user data transmission inside NFS-Mamont implementation.
//!
//! The buffer contract itself lives in [`nfs_mamont_protocol::Buffer`].

use std::future::Future;
use std::num::NonZeroUsize;

use nfs_mamont_protocol::Buffer;

/// Allocates buffers for user data transmission inside NFS-Mamont implementation.
pub trait Allocator {
    /// Type of buffer returned by this allocator.
    type Buffer: Buffer;

    /// Returns a buffer of at least `size` bytes.
    ///
    /// Waits until enough memory is available, so the returned future may stay
    /// pending while the pool is exhausted.
    ///
    /// # Parameters
    ///
    /// - `size` --- minimum size of the returned buffer in bytes.
    ///
    /// # Returns
    ///
    /// Returns [`None`] if `size` is greater than [`Allocator::capacity`],
    /// since such a request can never be satisfied.
    fn allocate(&self, size: NonZeroUsize) -> impl Future<Output = Option<Self::Buffer>> + Send;

    /// Returns the largest size [`Allocator::allocate`] can ever satisfy.
    ///
    /// Callers that are free to shorten their request (for example NFSv3 `READ`,
    /// where a short read is legal) should clamp to this value instead of
    /// failing on an oversized request.
    fn capacity(&self) -> NonZeroUsize;

    /// Returns the total size of the buffers that may be allocated and not yet dropped
    /// at the same time, over all callers, or [`None`] if the allocator has no such bound.
    ///
    /// Unlike [`Allocator::capacity`], which bounds one allocation, this bounds their sum;
    /// the two are equal only if one allocation may take the whole pool.
    ///
    /// The server shares the pool between the connections: by default one connection
    /// may hold a part of it, see [`crate::ServerContext::with_max_data_per_connection`].
    /// Without a pool size there is no such default.
    fn pool_size(&self) -> Option<NonZeroUsize> {
        None
    }
}
