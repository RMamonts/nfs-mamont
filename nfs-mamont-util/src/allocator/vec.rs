//! Defines [`VecAllocator`] --- per-request allocator backed by fresh [`Vec`]s.

use std::num::NonZeroUsize;

use nfs_mamont::{Allocator, Buffer};

/// [`Allocator`] that grows a fresh, exactly-sized `Vec<u8>` for every request.
///
/// Unlike the [`PoolAllocator`](super::PoolAllocator), it reserves no memory up
/// front: each allocation pays for its own heap allocation, and the memory is
/// freed when the buffer is dropped. It targets deployments that do not want to
/// size and reserve a pool in advance. Buffers are independent, so there is no
/// bound on what may be outstanding at once and [`Allocator::pool_size`]
/// reports [`None`].
pub struct VecAllocator {
    capacity: NonZeroUsize,
}

impl VecAllocator {
    /// Creates an allocator that satisfies requests of at most `max_size` bytes.
    ///
    /// `max_size` is the per-request limit reported by [`Allocator::capacity`],
    /// not a reservation: nothing is allocated before the first
    /// [`Allocator::allocate`] call. Requests above the limit are rejected with
    /// [`None`].
    pub fn new(max_size: NonZeroUsize) -> Self {
        Self { capacity: max_size }
    }
}

impl Allocator for VecAllocator {
    type Buffer = VecBuffer;

    async fn allocate(&self, size: NonZeroUsize) -> Option<Self::Buffer> {
        if size > self.capacity {
            return None;
        }

        Some(VecBuffer::new(size.get()))
    }

    fn capacity(&self) -> NonZeroUsize {
        self.capacity
    }
}

/// Buffer backed by a single heap-allocated, zero-filled `Vec<u8>`.
///
/// Yields the whole requested size as one chunk: [`Buffer::chunks`] and
/// [`Buffer::chunks_mut`] iterate over it in a single step. The backing memory
/// is freed when the buffer is dropped.
pub struct VecBuffer {
    data: Vec<u8>,
}

impl VecBuffer {
    /// Returns a zero-filled buffer of `len` bytes.
    fn new(len: usize) -> Self {
        Self { data: vec![0u8; len] }
    }
}

impl Buffer for VecBuffer {
    fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_ {
        // An empty buffer yields no chunks, mirroring the pool-backed `Slice`.
        std::iter::once(self.data.as_slice()).filter(|chunk| !chunk.is_empty())
    }

    fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_ {
        // An empty buffer yields no chunks, mirroring the pool-backed `Slice`.
        std::iter::once(self.data.as_mut_slice()).filter(|chunk| !chunk.is_empty())
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn empty() -> Self {
        Self { data: Vec::new() }
    }
}
