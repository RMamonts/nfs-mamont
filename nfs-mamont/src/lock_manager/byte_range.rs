/// Errors that can occur when constructing or manipulating a [`ByteRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// start > end (for example, 10..5).
    InvalidBounds { start: usize, end: usize },
    /// start + length exceeded usize::MAX.
    Overflow,
}

/// A contiguous range of byte offsets, either bounded `[start, end)` or right-unbounded `[start, +∞)`.
///
/// The lower bound is inclusive, while the upper bound is exclusive.
pub struct ByteRange {
    start: usize,
    /// None — open upper limit (+∞)
    end: Option<usize>,
}

impl ByteRange {
    /// Creates the finite half-interval [start, end).
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::InvalidBounds`] if `start > end`.
    pub fn bounded(start: usize, end: usize) -> Result<Self, RangeError> {
        if start > end {
            return Err(RangeError::InvalidBounds { start, end });
        }
        Ok(Self { start, end: Some(end) })
    }

    /// An unbounded range starting at zero
    pub fn unbounded() -> Self {
        Self { start: 0, end: None }
    }

    /// An interval starting at start with no upper bound.
    pub fn from(start: usize) -> Self {
        Self { start, end: None }
    }

    /// Creates a bounded interval starting at `offset` with the given `length`.
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::Overflow`] if `offset + length` exceeds `usize::MAX`.
    pub fn from_offset_len(offset: usize, length: usize) -> Result<Self, RangeError> {
        let end = offset.checked_add(length).ok_or(RangeError::Overflow)?;
        Ok(Self { start: offset, end: Some(end) })
    }
}
