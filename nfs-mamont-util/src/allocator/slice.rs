//! Defines [`Slice`] --- list of buffers bounded by custom byte range.

use std::sync::Arc;

use nfs_mamont_protocol::Buffer;

/// Represents bounded by custom range list of buffers.
#[cfg_attr(test, derive(Debug))]
pub struct Slice {
    buffers: Vec<super::UnownedBuffer>,
    range: std::ops::Range<usize>,
    state: Option<Arc<super::state::PoolState>>,
}

impl Slice {
    /// Returns new [`Slice`] of specified buffers.
    ///
    /// # Parameters
    ///
    /// - `buffers` --- vec of buffers.
    /// - `range` --- range to which slice will allow access.
    /// - `state` --- allocator state to return buffers and restore permits.
    ///
    /// # Panics
    ///
    /// Panics if `range.start > range.end`, if `range.end` exceeds the total
    /// length of `buffers`, or if any buffer is empty. All of these are bugs
    /// in the caller.
    //
    // Deliberately `pub(crate)`: `Slice` is re-exported as a public type, but
    // `new` must not become public API — it takes pool-internal buffers and
    // state and bypasses the allocator's accounting. (`pub` would leak through
    // the re-export, `pub(super)`/`pub(in)` are banned by the project style.)
    pub(crate) fn new(
        buffers: Vec<super::UnownedBuffer>,
        range: std::ops::Range<usize>,
        state: Option<Arc<super::state::PoolState>>,
    ) -> Self {
        assert!(
            range.start <= range.end,
            "Slice::new: invalid range {}..{} (start > end); this is a bug in the caller",
            range.start,
            range.end
        );

        let mut len = 0;
        for buffer in &buffers {
            assert!(
                !buffer.is_empty(),
                "Slice::new: zero-length buffer passed; this is a bug in the caller"
            );
            len += buffer.len();
        }

        assert!(
            range.end <= len,
            "Slice::new: range end {} exceeds total buffer length {}; this is a bug in the caller",
            range.end,
            len
        );

        Self { buffers, range, state }
    }

    /// Returns an empty slice that owns no buffers.
    pub fn empty() -> Self {
        Self { buffers: Vec::new(), range: 0..0, state: None }
    }

    /// Returns the total number of bytes available in this slice.
    pub fn len(&self) -> usize {
        self.range.len()
    }

    pub fn is_empty(&self) -> bool {
        self.range.len() == 0
    }

    pub fn iter_mut(&mut self) -> IterMut<'_> {
        self.into_iter()
    }

    pub fn iter(&self) -> Iter<'_> {
        self.into_iter()
    }

    /// Deallocates all buffers by returning them to the allocator state (pool)
    /// and restoring the corresponding permits on its semaphore.
    ///
    /// The allocator state is provided when constructing the slice via [`Self::new`].
    fn deallocate(&mut self) {
        if let Some(state) = &self.state {
            let count = self.buffers.len();
            for buffer in self.buffers.drain(..) {
                // Ignore allocator drop
                let _ = state.pool.push(buffer);
            }
            if count > 0 {
                state.semaphore.add_permits(count);
            }
        }
    }
}

impl Drop for Slice {
    fn drop(&mut self) {
        self.deallocate();
    }
}

/// Shared iterator over [`Slice`] buffers.
///
/// Return shared slices accordingly to [`Slice`] bounds.
pub struct Iter<'a> {
    slice_iter: std::slice::Iter<'a, super::UnownedBuffer>,
    range: std::ops::Range<usize>,
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let result = self.slice_iter.next()?;

            // save values for current step
            let len = result.len();
            let start = self.range.start;
            let end = self.range.end;

            if start == end {
                return None;
            }

            // make a progress
            self.range.start = self.range.start.saturating_sub(len);
            self.range.end = self.range.end.saturating_sub(len);

            if len > start {
                return Some(&result[start..end.min(len)]);
            }
        }
    }
}

impl<'a> IntoIterator for &'a Slice {
    type IntoIter = Iter<'a>;
    type Item = &'a [u8];

    fn into_iter(self) -> Self::IntoIter {
        Iter { slice_iter: self.buffers.iter(), range: self.range.clone() }
    }
}

/// Unique iterator over [`Slice`] buffers.
///
/// Return mutable slices accordingly to [`Slice`] bounds.
pub struct IterMut<'a> {
    slice_iter: std::slice::IterMut<'a, super::UnownedBuffer>,
    range: std::ops::Range<usize>,
}

impl<'a> Iterator for IterMut<'a> {
    type Item = &'a mut [u8];

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let result = self.slice_iter.next()?;

            // save values for current step
            let len = result.len();
            let start = self.range.start;
            let end = self.range.end;

            if start == end {
                return None;
            }

            // make a progress
            self.range.start = self.range.start.saturating_sub(len);
            self.range.end = self.range.end.saturating_sub(len);

            if len > start {
                return Some(&mut result[start..end.min(len)]);
            }
        }
    }
}

impl<'a> IntoIterator for &'a mut Slice {
    type IntoIter = IterMut<'a>;
    type Item = &'a mut [u8];

    fn into_iter(self) -> Self::IntoIter {
        IterMut { slice_iter: self.buffers.iter_mut(), range: self.range.clone() }
    }
}

#[cfg(test)]
impl PartialEq<[u8]> for Slice {
    fn eq(&self, other: &[u8]) -> bool {
        if self.range.len() == 1 && other.is_empty() {
            return true;
        }

        if self.range.len() != other.len() {
            return false;
        }

        let mut self_iter = self.iter();
        let mut block_self = self_iter.next();

        let mut other = other;

        loop {
            match block_self {
                None => return other.is_empty(),
                Some(mut cur_self) => {
                    loop {
                        let take = cur_self.len().min(other.len());

                        if cur_self[..take] != other[..take] {
                            return false;
                        }

                        cur_self = &cur_self[take..];
                        other = &other[take..];

                        if cur_self.is_empty() || other.is_empty() {
                            break;
                        }
                    }

                    block_self =
                        if cur_self.is_empty() { self_iter.next() } else { Some(cur_self) };
                }
            }
        }
    }
}

impl Buffer for Slice {
    fn chunks(&self) -> impl Iterator<Item = &[u8]> + Send + '_ {
        self.into_iter()
    }

    fn chunks_mut(&mut self) -> impl Iterator<Item = &mut [u8]> + Send + '_ {
        self.into_iter()
    }

    fn len(&self) -> usize {
        self.range.len()
    }

    fn is_empty(&self) -> bool {
        self.range.len() == 0
    }

    /// The whole buffers of the pool the slice is made of.
    fn footprint(&self) -> usize {
        let mut footprint = 0;
        for buffer in &self.buffers {
            footprint += buffer.len();
        }
        footprint
    }

    fn empty() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
impl PartialEq<Slice> for [u8] {
    fn eq(&self, other: &Slice) -> bool {
        other == self
    }
}
