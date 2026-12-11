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

    /// Returns the start and end minus the start, if the end is not None.
    pub fn start_and_length(&self) -> (u64, Option<u64>) {
        (self.start, self.end.map(|end| end.saturating_sub(self.start)))
    }

    /// Returns `true` if `self` and `other` share at least one offset.
    pub fn overlaps(&self, other: &Self) -> bool {
        let self_before_other = self.end.is_some_and(|e| e <= other.start);
        let other_before_self = other.end.is_some_and(|e| e <= self.start);
        !self_before_other && !other_before_self
    }

    /// Returns `true` if `self` and `other` overlap or are directly adjacent (`[0, 10)` and `[10, 20)`).
    pub fn touches_or_overlaps(&self, other: &Self) -> bool {
        let self_before = self.end.is_some_and(|e| e < other.start);
        let other_before = other.end.is_some_and(|e| e < self.start);
        !self_before && !other_before
    }

    /// Merges two overlapping or adjacent ranges into one.
    pub fn merge(&self, other: &Self) -> Option<Self> {
        if !self.touches_or_overlaps(other) {
            return None;
        }
        let start = self.start.min(other.start);
        let end = match (self.end, other.end) {
            (Some(a), Some(b)) => Some(a.max(b)),
            _ => None,
        };
        Some(Self { start, end })
    }

    /// Removes `cut` from `self`, returning up to two remaining sub-ranges `(left, right)`.
    pub fn subtract(&self, cut: &Self) -> (Option<Self>, Option<Self>) {
        if !self.overlaps(cut) {
            return (Some(*self), None);
        }

        let left =
            (self.start < cut.start).then_some(Self { start: self.start, end: Some(cut.start) });

        let right = match (cut.end, self.end) {
            (Some(cut_end), None) => Some(Self { start: cut_end, end: None }),
            (Some(cut_end), Some(self_end)) if cut_end < self_end => {
                Some(Self { start: cut_end, end: Some(self_end) })
            }
            _ => None,
        };

        (left, right)
    }

    /// Returns `true` if `self` completely covers `other`.
    pub fn contains_range(&self, other: &Self) -> bool {
        self.start <= other.start
            && match (self.end, other.end) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(self_end), Some(other_end)) => self_end >= other_end,
            }
    }
}

#[cfg(test)]
mod test {
    use crate::lock_manager::offset_range::{OffsetRange, RangeError};

    #[test]
    fn start_and_length_returns_0_and_none_for_unbounded() {
        assert_eq!((0, None), OffsetRange::unbounded().start_and_length())
    }

    #[test]
    fn start_and_length_returns_empty_length_for_range_without_upper_bound() {
        assert_eq!((10, None), OffsetRange::from_start(10).start_and_length())
    }

    #[test]
    fn start_and_length_returns_u64_max_length_for_u64_max_upper_bound() {
        assert_eq!(
            (0, Some(u64::MAX)),
            OffsetRange::bounded(0, u64::MAX).unwrap().start_and_length()
        );
    }

    #[test]
    fn start_and_length_returns_correct_value_for_standard_range() {
        assert_eq!((10, Some(15)), OffsetRange::bounded(10, 25).unwrap().start_and_length())
    }

    #[test]
    fn contains_range_returns_true_for_identical_bounded_range() {
        let range = OffsetRange::bounded(10, 30).unwrap();

        assert!(range.contains_range(&range));
    }

    #[test]
    fn contains_range_returns_false_when_other_starts_earlier() {
        let outer = OffsetRange::bounded(10, 30).unwrap();
        let shifted_left = OffsetRange::bounded(9, 25).unwrap();

        assert!(!outer.contains_range(&shifted_left));
    }

    #[test]
    fn contains_range_returns_false_when_other_ends_later() {
        let outer = OffsetRange::bounded(10, 30).unwrap();
        let shifted_right = OffsetRange::bounded(15, 31).unwrap();

        assert!(!outer.contains_range(&shifted_right));
    }

    #[test]
    fn contains_range_returns_true_when_unbounded_covers_later_bounded_range() {
        let unbounded = OffsetRange::from_start(10);
        let bounded = OffsetRange::bounded(10, 30).unwrap();

        assert!(unbounded.contains_range(&bounded));
    }

    #[test]
    fn contains_range_returns_false_when_unbounded_starts_after_other() {
        let unbounded = OffsetRange::from_start(10);
        let earlier = OffsetRange::bounded(9, 20).unwrap();

        assert!(!unbounded.contains_range(&earlier));
    }

    #[test]
    fn contains_range_returns_false_when_bounded_checked_against_unbounded() {
        let bounded = OffsetRange::bounded(10, u64::MAX).unwrap();
        let unbounded = OffsetRange::from_start(10);

        assert!(!bounded.contains_range(&unbounded));
    }

    #[test]
    fn bounded_returns_invalid_bounds_if_start_is_greater_than_end() {
        let err = OffsetRange::bounded(100, 0).unwrap_err();
        assert_eq!(err, RangeError::InvalidBounds);
    }

    #[test]
    fn bounded_returns_invalid_bounds_if_start_equals_end() {
        let err = OffsetRange::bounded(10, 10).unwrap_err();
        assert_eq!(err, RangeError::InvalidBounds);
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

    #[test]
    fn touches_or_overlaps_returns_true_when_bounded_ranges_intersect() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(15, 25).unwrap();
        assert!(a.touches_or_overlaps(&b));
        assert!(b.touches_or_overlaps(&a));
    }

    #[test]
    fn touches_or_overlaps_returns_true_when_bounded_ranges_are_adjacent() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(20, 30).unwrap();
        assert!(a.touches_or_overlaps(&b));
        assert!(b.touches_or_overlaps(&a));
    }

    #[test]
    fn touches_or_overlaps_returns_false_when_bounded_ranges_are_disjoint() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(21, 30).unwrap();
        assert!(!a.touches_or_overlaps(&b));
        assert!(!b.touches_or_overlaps(&a));
    }

    #[test]
    fn touches_or_overlaps_returns_true_when_unbounded_starts_at_bounded_end() {
        let bounded = OffsetRange::bounded(10, 20).unwrap();
        let unbounded = OffsetRange::from_start(20);
        assert!(bounded.touches_or_overlaps(&unbounded));
        assert!(unbounded.touches_or_overlaps(&bounded));
    }

    #[test]
    fn merge_returns_combined_range_when_bounded_ranges_are_adjacent() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(20, 30).unwrap();
        let expected = OffsetRange::bounded(10, 30).unwrap();
        assert_eq!(a.merge(&b), Some(expected));
        assert_eq!(b.merge(&a), Some(expected));
    }

    #[test]
    fn merge_returns_combined_range_when_bounded_ranges_intersect() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(15, 25).unwrap();
        let expected = OffsetRange::bounded(10, 25).unwrap();
        assert_eq!(a.merge(&b), Some(expected));
        assert_eq!(b.merge(&a), Some(expected));
    }

    #[test]
    fn merge_returns_unbounded_range_when_adjacent_to_unbounded() {
        let bounded = OffsetRange::bounded(10, 20).unwrap();
        let unbounded = OffsetRange::from_start(20);
        let expected = OffsetRange::from_start(10);
        assert_eq!(bounded.merge(&unbounded), Some(expected));
        assert_eq!(unbounded.merge(&bounded), Some(expected));
    }

    #[test]
    fn merge_returns_none_when_ranges_are_disjoint() {
        let a = OffsetRange::bounded(10, 20).unwrap();
        let b = OffsetRange::bounded(25, 30).unwrap();
        assert_eq!(a.merge(&b), None);
        assert_eq!(b.merge(&a), None);
    }

    #[test]
    fn subtract_returns_unchanged_range_when_cut_is_disjoint() {
        let base = OffsetRange::bounded(10, 30).unwrap();
        let cut = OffsetRange::bounded(30, 40).unwrap();
        assert_eq!(base.subtract(&cut), (Some(base), None));
    }

    #[test]
    fn subtract_returns_none_when_cut_covers_entire_range() {
        let base = OffsetRange::bounded(10, 30).unwrap();
        let cut = OffsetRange::bounded(5, 35).unwrap();
        assert_eq!(base.subtract(&cut), (None, None));
    }

    #[test]
    fn subtract_returns_right_remainder_when_left_edge_is_cut() {
        let base = OffsetRange::bounded(10, 30).unwrap();
        let cut = OffsetRange::bounded(5, 15).unwrap();
        assert_eq!(base.subtract(&cut), (None, Some(OffsetRange::bounded(15, 30).unwrap())));
    }

    #[test]
    fn subtract_returns_left_remainder_when_right_edge_is_cut() {
        let base = OffsetRange::bounded(10, 30).unwrap();
        let cut = OffsetRange::bounded(25, 40).unwrap();
        assert_eq!(base.subtract(&cut), (Some(OffsetRange::bounded(10, 25).unwrap()), None));
    }

    #[test]
    fn subtract_splits_range_into_two_when_middle_is_cut() {
        let base = OffsetRange::bounded(10, 30).unwrap();
        let cut = OffsetRange::bounded(15, 25).unwrap();
        assert_eq!(
            base.subtract(&cut),
            (
                Some(OffsetRange::bounded(10, 15).unwrap()),
                Some(OffsetRange::bounded(25, 30).unwrap()),
            )
        );
    }

    #[test]
    fn subtract_splits_unbounded_range_when_bounded_middle_is_cut() {
        let base = OffsetRange::from_start(10);
        let cut = OffsetRange::bounded(20, 30).unwrap();
        assert_eq!(
            base.subtract(&cut),
            (Some(OffsetRange::bounded(10, 20).unwrap()), Some(OffsetRange::from_start(30)),)
        );
    }

    #[test]
    fn subtract_returns_left_bounded_remainder_when_unbounded_tail_is_cut() {
        let base = OffsetRange::from_start(10);
        let cut = OffsetRange::from_start(20);
        assert_eq!(base.subtract(&cut), (Some(OffsetRange::bounded(10, 20).unwrap()), None));
    }
}
