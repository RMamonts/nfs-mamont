//! Defines tests for [`crate::allocator::VecBuffer`] interface.

use std::num::NonZeroUsize;

use nfs_mamont::{Allocator, Buffer};

use crate::allocator::{VecAllocator, VecBuffer};

/// `Option::unwrap` is not a `const fn` before Rust 1.83, so consts are built through this helper.
const fn nonzero(value: usize) -> NonZeroUsize {
    match NonZeroUsize::new(value) {
        Some(value) => value,
        None => panic!("value must be non-zero"),
    }
}

#[tokio::test]
async fn empty_buffer_has_no_backing_memory() {
    let buffer = VecBuffer::empty();

    assert!(buffer.is_empty());
    assert_eq!(buffer.len(), 0);
    assert_eq!(buffer.chunks().count(), 0);
    assert_eq!(buffer.footprint(), 0);
}

#[tokio::test]
async fn chunks_yield_the_whole_buffer_in_a_single_step() {
    let allocator = VecAllocator::new(nonzero(1024));
    let buffer = allocator.allocate(nonzero(64)).await.unwrap();

    assert_eq!(buffer.len(), 64);

    let mut chunks = buffer.chunks();
    assert_eq!(chunks.next().unwrap().len(), 64);
    assert!(chunks.next().is_none());
}

#[tokio::test]
async fn chunks_mut_yield_the_whole_buffer_in_a_single_step() {
    let allocator = VecAllocator::new(nonzero(1024));
    let mut buffer = allocator.allocate(nonzero(64)).await.unwrap();

    let mut chunks = buffer.chunks_mut();
    assert_eq!(chunks.next().unwrap().len(), 64);
    assert!(chunks.next().is_none());
}
