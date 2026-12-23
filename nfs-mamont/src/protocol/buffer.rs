//! The byte buffer contract the codec and the vfs data path operate on.

/// Abstract byte buffer used by the codec and the vfs data path.
///
/// Implementations provide chunked read/write access to the allocated memory.
/// Buffers are produced by [`crate::allocator::Allocator`], which is free to
/// pool, slice or freshly allocate them; the protocol layer only needs the
/// byte access contract.
pub trait Buffer: Send + Sync {
    /// Returns an iterator over read-only byte chunks of this buffer.
    fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_;

    /// Returns an iterator over mutable byte chunks of this buffer.
    fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_;

    /// Returns the total number of bytes in the buffer.
    fn len(&self) -> usize;

    /// Returns `true` if the buffer is empty.
    fn is_empty(&self) -> bool;

    /// Returns how much allocator memory the buffer holds, at least [`Self::len`]: a pool
    /// of whole buffers serves a short request with a full one. Limits on allocator
    /// memory count this. The default suits allocators that allocate exactly what is
    /// asked.
    fn footprint(&self) -> usize {
        self.len()
    }

    /// Creates an empty, zero-length buffer with no backing memory.
    fn empty() -> Self
    where
        Self: Sized;
}
