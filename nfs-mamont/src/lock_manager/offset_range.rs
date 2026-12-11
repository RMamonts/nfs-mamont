/// Errors that can occur when constructing or manipulating a [`OffsetRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// The lower bound is greater than or equal to the upper bound (`start >= end`).
    InvalidBounds,
    /// start + length exceeded u64::MAX.
    Overflow,
}

/// A contiguous range of offsets, either bounded `[start, end)` or right-unbounded `[start, +∞)`.
///
/// The lower bound is inclusive, while the upper bound is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OffsetRange {
    start: u64,
    /// None — open upper limit (+∞)
    end: Option<u64>,
}

impl OffsetRange {
    /// Creates the finite half-interval [start, end).
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::InvalidBounds`] if `start >= end`.
    pub fn bounded(start: u64, end: u64) -> Result<Self, RangeError> {
        if start >= end {
            return Err(RangeError::InvalidBounds);
        }
        Ok(Self { start, end: Some(end) })
    }

    /// An unbounded range starting at zero
    pub fn unbounded() -> Self {
        Self { start: 0, end: None }
    }

    /// An interval starting at start with no upper bound.
    pub fn from_start(start: u64) -> Self {
        Self { start, end: None }
    }

    /// Creates a bounded interval starting at `offset` with the given `length`.
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::Overflow`] if `offset + length` exceeds `u64::MAX`.
    pub fn from_offset_len(offset: u64, length: u64) -> Result<Self, RangeError> {
        if length == 0 {
            return Err(RangeError::InvalidBounds);
        }
        let end = offset.checked_add(length).ok_or(RangeError::Overflow)?;
        Ok(Self { start: offset, end: Some(end) })
    }

    /// Returns the beginning of the range.
    pub fn start(&self) -> u64 {
        self.start
    }

    /// Returns the end of the range (the right border is not inclusive).
    pub fn end(&self) -> Option<u64> {
        self.end
    }

    /// Returns `true` if `self` and `other` share at least one offset.
    pub fn overlaps(&self, other: &Self) -> bool {
        let self_before_other = self.end.is_some_and(|e| e <= other.start);
        let other_before_self = other.end.is_some_and(|e| e <= self.start);
        !self_before_other && !other_before_self
    }
}

#[cfg(test)]
mod test {
    use crate::lock_manager::offset_range::{OffsetRange, RangeError};

    #[test]
    fn bounded_returns_invalid_bounds_if_start_is_greater_than_end() {
        let err = OffsetRange::bounded(100, 0).unwrap_err();
        assert_eq!(err, RangeError::InvalidBounds);
    }

    #[test]
    fn bounded_returns_range_if_start_is_less_than_end() {
        let range = OffsetRange::bounded(0, 100).unwrap();
        assert_eq!(range.start(), 0);
        assert_eq!(range.end(), Some(100));
    }

    #[test]
    fn bounded_returns_invalid_bounds_if_start_equals_end() {
        let err = OffsetRange::bounded(10, 10).unwrap_err();
        assert_eq!(err, RangeError::InvalidBounds);
    }

    #[test]
    fn from_offset_len_returns_range_when_valid() {
        let range = OffsetRange::from_offset_len(100, 50).unwrap();
        assert_eq!(range.start(), 100);
        assert_eq!(range.end(), Some(150));
    }

    #[test]
    fn from_offset_len_returns_invalid_bounds_if_length_is_zero() {
        let err = OffsetRange::from_offset_len(100, 0).unwrap_err();
        assert_eq!(err, RangeError::InvalidBounds);
    }

    #[test]
    fn from_offset_len_returns_overflow_if_sum_exceeds_max() {
        let err = OffsetRange::from_offset_len(u64::MAX - 5, 10).unwrap_err();
        assert_eq!(err, RangeError::Overflow);
    }

    #[test]
    fn overlaps_returns_true_when_bounded_ranges_intersect() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(15, 25).unwrap();
        assert!(a.overlaps(&b));
        assert!(b.overlaps(&a));
    }

    #[test]
    fn overlaps_returns_false_when_bounded_ranges_are_adjacent() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(20, 30).unwrap();
        assert!(!a.overlaps(&b));
        assert!(!b.overlaps(&a));
    }

    #[test]
    fn overlaps_returns_false_when_bounded_ranges_are_disjoint() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(25, 30).unwrap();
        assert!(!a.overlaps(&b));
        assert!(!b.overlaps(&a));
    }

    #[test]
    fn overlaps_returns_true_when_unbounded_range_intersects_bounded() {
        let bounded = OffsetRange::bounded(10, 20).unwrap();
        let unbounded = OffsetRange::from_start(15);
        assert!(bounded.overlaps(&unbounded));
        assert!(unbounded.overlaps(&bounded));
    }

    #[test]
    fn overlaps_returns_false_when_unbounded_starts_at_bounded_end() {
        let bounded = OffsetRange::bounded(10, 20).unwrap();
        let unbounded = OffsetRange::from_start(20);
        assert!(!bounded.overlaps(&unbounded));
        assert!(!unbounded.overlaps(&bounded));
    }

    #[test]
    fn overlaps_returns_true_for_two_unbounded_ranges() {
        let a = OffsetRange::from_start(10);
        let b = OffsetRange::from_start(100);
        assert!(a.overlaps(&b));
        assert!(b.overlaps(&a));
    }
}
