//! How the reads of a [`Store`](super::Store) cut a range into buckets and pick the
//! sample at a time.

/// How a range of time is cut into buckets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Every {
    /// The whole range as one bucket.
    All,
    /// Buckets that start at `offset + k·step` nanoseconds, the first one at the start
    /// of the range. A step of 0 has no answer.
    Step { step: u64, offset: u64 },
    /// This many buckets of equal length, at most one per nanosecond.
    Count(usize),
}

/// Bins of equal width, the first starting at `start`, of a histogram.
#[cfg(any(feature = "widgets", feature = "mcp"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Bins {
    pub start: f64,
    pub width: f64,
    pub count: usize,
}

#[cfg(any(feature = "widgets", feature = "mcp"))]
impl Bins {
    /// The lower edge of the `index`th bin, the upper edge of the last one at `count`.
    #[cfg(feature = "widgets")]
    pub(crate) fn edge(&self, index: usize) -> f64 {
        self.start + index as f64 * self.width
    }

    #[cfg(feature = "widgets")]
    pub(crate) fn center(&self, index: usize) -> f64 {
        self.start + (index as f64 + 0.5) * self.width
    }

    /// The bin of `value`, the first or the last one for values beyond them, so that a
    /// value at the end of a fixed range or just outside by rounding is in the last.
    pub(crate) fn index(&self, value: f64) -> usize {
        let index = ((value - self.start) / self.width).floor().max(0.0) as usize;
        index.min(self.count - 1)
    }

    /// The bin at `value` on the value axis, `None` beyond the bins.
    #[cfg(feature = "widgets")]
    pub(crate) fn at(&self, value: f64) -> Option<usize> {
        (self.start..self.edge(self.count))
            .contains(&value)
            .then(|| self.index(value))
    }
}

/// Which sample is the one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The last at or before it, the one current then.
    AtOrBefore,
    /// The first at or after it.
    AtOrAfter,
    /// The closest, the earlier of two as close.
    Nearest,
}
