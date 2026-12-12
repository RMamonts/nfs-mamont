//! Defines tests for [`crate::allocator::VecAllocator`] implementation.

use std::num::NonZeroUsize;

use nfs_mamont::{Allocator, Buffer};

use crate::allocator::VecAllocator;

/// `Option::unwrap` is not a `const fn` before Rust 1.83, so consts are built through this helper.
const fn nonzero(value: usize) -> NonZeroUsize {
    match NonZeroUsize::new(value) {
        Some(value) => value,
        None => panic!("value must be non-zero"),
    }
}

#[tokio::test]
async fn allocate_satisfies_any_size_up_to_capacity() {
    const MAX_SIZE: NonZeroUsize = nonzero(1024);
    const CASES: &[usize] = &[1, 13, 500, 1024];

    let allocator = VecAllocator::new(MAX_SIZE);

    for &size in CASES {
        let buffer = allocator.allocate(NonZeroUsize::new(size).unwrap()).await.unwrap();

        assert_eq!(buffer.len(), size);
        assert_eq!(buffer.footprint(), size);

        let mut chunks = buffer.chunks();
        assert_eq!(chunks.next().unwrap().len(), size);
        assert!(chunks.next().is_none());
    }
}

#[tokio::test]
async fn allocate_zeroes_the_buffer() {
    const ALLOC_SIZE: NonZeroUsize = nonzero(256);

    let allocator = VecAllocator::new(nonzero(1024));
    let buffer = allocator.allocate(ALLOC_SIZE).await.unwrap();

    assert_eq!(buffer.chunks().next().unwrap(), [0u8; 256]);
}

#[tokio::test]
async fn allocate_writes_and_reads_back_data() {
    const DATA: &[u8] = b"hello, vec-backed buffer";

    let allocator = VecAllocator::new(nonzero(4096));
    let mut buffer = allocator.allocate(NonZeroUsize::new(DATA.len()).unwrap()).await.unwrap();

    buffer.chunks_mut().next().unwrap().copy_from_slice(DATA);

    let chunks: Vec<&[u8]> = buffer.chunks().collect();
    assert_eq!(chunks, [DATA]);
}

#[tokio::test]
async fn allocate_more_than_capacity_returns_none() {
    const MAX_SIZE: NonZeroUsize = nonzero(1024);

    let allocator = VecAllocator::new(MAX_SIZE);
    let requested = NonZeroUsize::new(MAX_SIZE.get() + 1).unwrap();

    assert!(allocator.allocate(requested).await.is_none());
}

#[test]
fn capacity_returns_max_size() {
    const MAX_SIZE: NonZeroUsize = nonzero(1024);

    let allocator = VecAllocator::new(MAX_SIZE);

    assert_eq!(allocator.capacity(), MAX_SIZE);
}

#[test]
fn pool_size_is_none() {
    const MAX_SIZE: NonZeroUsize = nonzero(1024);

    let allocator = VecAllocator::new(MAX_SIZE);

    assert_eq!(allocator.pool_size(), None);
}
