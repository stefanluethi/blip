//! Searching ascending timestamps, in nanoseconds.

use std::ops::Range;

/// Index of the first item at or after `t`.
pub fn lower_bound_by<T>(items: &[T], t: u64, time: impl Fn(&T) -> u64) -> usize {
    // items are ascending
    items.partition_point(|item| time(item) < t)
}

/// Index of the first item after `t`.
pub fn upper_bound_by<T>(items: &[T], t: u64, time: impl Fn(&T) -> u64) -> usize {
    // items are ascending
    items.partition_point(|item| time(item) <= t)
}

/// The items from `start` up to `end`, without `end`. Empty if `end <= start`.
pub fn between_by<T>(
    items: &[T],
    (start, end): (u64, u64),
    time: impl Fn(&T) -> u64,
) -> Range<usize> {
    let first = lower_bound_by(items, start, &time);
    first..first + lower_bound_by(&items[first..], end, &time)
}

#[cfg(test)]
mod tests;
