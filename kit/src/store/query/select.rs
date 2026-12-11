//! A query of a store, written as a chain from the path through the range to what is
//! selected, as in a time-series database: `from(path).range(a, b).aggregate_window(…)`.

use super::Loaded;
use super::Store;
use super::answer::{Answer, Buckets, Column, Rows, Runs, Sample};
use crate::store::triggers::{Edge, State};
use std::marker::PhantomData;

/// A query of the samples of a trace at [`Query::path`], made by [`from`]. The type of
/// its answer `A` follows from the chain; [`Store::query`] takes it as the untyped
/// [`Answer`].
#[derive(Debug)]
pub struct Query<'a, A = Answer> {
    /// The path of a trace, or of an element of an array trace, e.g. `imu.acc[0]`.
    pub path: &'a str,
    /// The timestamps in nanoseconds the query reads, both included.
    pub range: (u64, u64),
    /// What is selected of the samples in the range.
    pub select: Select<'a>,
    answer: PhantomData<fn() -> A>,
}

impl<A> Clone for Query<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A> Copy for Query<'_, A> {}

/// What a [`Query`] selects of the samples in its range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Select<'a> {
    /// The range cut into buckets as `every` says, each answered with a column per
    /// aggregate in `aggs` (see [`Buckets`]), empty buckets as `fill` says.
    Buckets {
        every: Every,
        aggs: &'a [Agg],
        fill: Fill,
    },
    /// The sample at `time` nanoseconds as `pick` says, as it is, also a null; none if
    /// there is no such sample in the range.
    At { time: u64, pick: Pick },
    /// The runs of equal values in the range, at most `limit`, see [`Runs`]. Neighbouring
    /// runs narrower than `min_width` nanoseconds merge into one without a value; a run
    /// of nulls is a gap and merges with none. A run that holds on counts to the end of
    /// the range.
    Runs { min_width: u64, limit: usize },
    /// The samples of the trace at `y` in the range, each paired with the value of the
    /// trace at [`Query::path`] current at its time, NaN where either is null or there
    /// is none. Of more than `max_points`, every n-th, counted back from the newest.
    Join { y: &'a str, max_points: usize },
    /// The time of the first sample in the range that matches, none if no sample does or
    /// the path is a whole array trace.
    Find(&'a Match),
    /// The samples of the range as they are, at most `limit`, see [`Rows`].
    Raw { limit: usize },
}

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

/// What a bucket is answered with: a column of [`Buckets`] each. The selectors (first,
/// last, min, max) give a sample with a finite value with its own time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Agg {
    /// The samples with a finite value (texts that are not null).
    Count,
    /// The first sample with a finite value.
    First,
    /// The last sample with a finite value.
    Last,
    /// The sample with the lowest finite value, the first of equal ones.
    Min,
    /// The sample with the highest finite value, the first of equal ones.
    Max,
    /// The samples without a finite value (null, infinite), which a plot shows as a
    /// gap. With [`Agg::Count`], all samples.
    Gap,
    /// The mean of the finite values, NaN without one.
    Mean(Weight),
    /// The root mean square of the finite values, NaN without one.
    Rms(Weight),
    /// The population standard deviation of the finite values, NaN without one.
    StdDev(Weight),
    /// An estimate of the quantile of the finite values at this part of them, 0.5 for
    /// the median, as numpy's default (type 7), NaN without one. It lies between the
    /// exact quantiles 0.005 below and above, and 0 and 1 give the exact lowest and
    /// highest value.
    Quantile(f64),
    /// The lowest finite value at or above this bound, NaN without one.
    MinAbove(f64),
    /// The highest finite value at or below this bound, NaN without one.
    MaxBelow(f64),
    /// The finite values below `low` and above `high` in ascending order, each at least
    /// `resolution` above the one before: of values closer, the lowest stands for them.
    Outside {
        low: f64,
        high: f64,
        resolution: f64,
    },
    /// The finite values counted in `bins`, those outside `within`, if set, and the
    /// infinite ones below or above them, see [`Counts`](super::Counts).
    Histogram {
        bins: Bins,
        within: Option<(f64, f64)>,
    },
    /// The average length in seconds of the full cycles across the mid level of the
    /// bucket and the part of them that is high, `None` without a full cycle. An edge is
    /// where the curve crosses the mid level, between samples if `linear`, else at the
    /// sample after; a value must go past the level by a tenth of the peak to peak to
    /// count, and a gap ends a cycle. The samples before and after the bucket take
    /// part, as with [`Weight::Time`].
    Cycles { linear: bool },
}

/// How the values of a bucket are weighed in a mean, RMS or standard deviation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// Each sample once.
    Count,
    /// By the time each value holds, until the next sample: the sample before the
    /// bucket holds into it from its start, the newest sample holds for no time. If no
    /// sample holds for any time, each counts once.
    Time,
}

/// Bins of equal width, the first starting at `start`, for [`Agg::Histogram`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bins {
    pub start: f64,
    pub width: f64,
    pub count: usize,
}

impl Bins {
    /// The lower edge of the `index`th bin, the upper edge of the last one at `count`.
    pub fn edge(&self, index: usize) -> f64 {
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

/// The selectors a plot draws a bucket with, and its gaps.
pub const M4: &[Agg] = &[Agg::First, Agg::Min, Agg::Max, Agg::Last, Agg::Gap];

/// What a bucket without samples is answered with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    /// Nothing: the bucket is left out.
    #[default]
    None,
    /// The bucket is kept without a value: NaN in values, `None` in selectors.
    Null,
    /// The last sample before the bucket, per element, as it is: the selectors give it
    /// with its own time, counts are 0. As [`Fill::Null`] where there is none.
    Previous,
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

/// What [`Select::Find`] looks for in the samples of a trace.
#[derive(Clone, Debug, PartialEq)]
pub enum Match {
    /// A number that crosses `level` in the direction of `edge` from the last number
    /// before it, also one before the range; reaching the level counts, nulls are passed
    /// over. Where the store holds no number before the range, the first one crosses
    /// from `before`, e.g. the last one a trigger saw before the store dropped it.
    Crosses {
        level: f64,
        edge: Edge,
        before: Option<f64>,
    },
    /// A sample that holds the state: a number, or a text, or a number with that label.
    Equals(State),
}

/// The start of a [`Query`]: the samples at `path`, a trace or an element of an array
/// trace.
///
/// ```
/// use blip_kit::store::{Agg, Every, Fill, MemoryStore, Pick, Store, from};
///
/// let store = MemoryStore::default();
/// // the lowest and highest sample in each of 100 buckets of the first second
/// let buckets = from("adc")
///     .range(0, 999_999_999)
///     .aggregate_window(Every::Count(100), &[Agg::Min, Agg::Max])
///     .fill(Fill::Null)
///     .of(&store);
/// // the sample current at 0.5 s, from a store known only as the trait
/// let sample = from("adc").at(500_000_000, Pick::AtOrBefore).of(&store as &dyn Store);
/// // the store holds no `adc`
/// assert!(buckets.data.is_none() && sample.data.is_none());
/// ```
pub fn from(path: &str) -> Source<'_> {
    Source { path }
}

/// A query with its path, made by [`from`]. A selection over a range needs one first:
///
/// ```compile_fail
/// use blip_kit::store::{Every, M4, from};
/// let query = from("adc").aggregate_window(Every::All, M4);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    path: &'a str,
}

impl<'a> Source<'a> {
    /// The samples from `start` to `stop` nanoseconds, both included.
    pub fn range(self, start: u64, stop: u64) -> Ranged<'a> {
        Ranged {
            path: self.path,
            range: (start, stop),
        }
    }

    /// The sample at `time` nanoseconds, of all there are.
    pub fn at(self, time: u64, pick: Pick) -> Query<'a, Sample> {
        query(self.path, (0, u64::MAX), Select::At { time, pick })
    }
}

/// A query with its path and range, made by [`Source::range`]. The value at a time
/// takes no range:
///
/// ```compile_fail
/// use blip_kit::store::{Pick, from};
/// let query = from("adc").range(0, 10).at(5, Pick::AtOrBefore);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Ranged<'a> {
    path: &'a str,
    range: (u64, u64),
}

impl<'a> Ranged<'a> {
    /// The range cut into buckets as `every` says, each with a column per aggregate of
    /// `aggs`; empty buckets are left out unless [`Query::fill`] says otherwise.
    pub fn aggregate_window(self, every: Every, aggs: &'a [Agg]) -> Query<'a, Buckets> {
        let fill = Fill::None;
        query(self.path, self.range, Select::Buckets { every, aggs, fill })
    }

    /// The runs of equal values in the range, those narrower than `min_width`
    /// nanoseconds next to each other merged, the first `limit` of them.
    pub fn runs(self, min_width: u64, limit: usize) -> Query<'a, Runs> {
        query(self.path, self.range, Select::Runs { min_width, limit })
    }

    /// The samples of `y` in the range paired with the value of this path current at
    /// each, as `[x, y]`, at most `max_points` of them with the newest.
    pub fn join(self, y: &'a str, max_points: usize) -> Query<'a, Vec<[f64; 2]>> {
        query(self.path, self.range, Select::Join { y, max_points })
    }

    /// The time of the first sample of the range that matches `condition`. It needs a
    /// range, as a selection over one:
    ///
    /// ```compile_fail
    /// use blip_kit::store::{Match, from, triggers::State};
    /// let query = from("adc").find(&Match::Equals(State::Number(1.0)));
    /// ```
    pub fn find(self, condition: &'a Match) -> Query<'a, u64> {
        query(self.path, self.range, Select::Find(condition))
    }

    /// The samples of the range as they are, the first `limit` of them, and the time to
    /// go on from if there are more.
    pub fn raw(self, limit: usize) -> Query<'a, Rows> {
        query(self.path, self.range, Select::Raw { limit })
    }
}

impl Query<'_, Buckets> {
    /// What the buckets without samples are answered with.
    pub fn fill(mut self, fill: Fill) -> Self {
        if let Select::Buckets { fill: filled, .. } = &mut self.select {
            *filled = fill;
        }
        self
    }
}

impl<'a, A: Reply> Query<'a, A> {
    /// The answer of `store`, `None` for a path it does not hold and for an answer that
    /// does not fit the query: of another kind than selected, more than its limit, a
    /// match outside the range, or buckets without a column of the kind and length of
    /// each aggregate, or histograms of other bins.
    pub fn of(&self, store: &(impl Store + ?Sized)) -> Loaded<Option<A>> {
        store.query(&self.untyped()).map(|answer| {
            answer
                .filter(|answer| self.select.answered_by(self.range, answer))
                .and_then(A::take)
        })
    }

    /// The query with the untyped [`Answer`], as a store takes it.
    pub fn untyped(&self) -> Query<'a> {
        query(self.path, self.range, self.select)
    }
}

fn query<'a, A>(path: &'a str, range: (u64, u64), select: Select<'a>) -> Query<'a, A> {
    Query {
        path,
        range,
        select,
        answer: PhantomData,
    }
}

impl Select<'_> {
    /// Whether `answer` is of the kind this selects over `range`, within its limit, and
    /// buckets with a column of the kind and length of each aggregate.
    fn answered_by(&self, (start, stop): (u64, u64), answer: &Answer) -> bool {
        match (self, answer) {
            (Select::At { .. }, Answer::Sample(_)) => true,
            (Select::Find(_), Answer::Hit(time)) => (start..=stop).contains(time),
            (Select::Runs { limit, .. }, Answer::Runs(runs)) => runs.runs.len() <= *limit,
            (Select::Join { max_points, .. }, Answer::Points(points)) => {
                points.len() <= *max_points
            }
            (Select::Raw { limit }, Answer::Rows(rows)) => rows.samples.len() <= *limit,
            (Select::Buckets { aggs, .. }, Answer::Buckets(buckets)) => {
                let len = buckets.starts.len().checked_mul(buckets.lanes);
                aggs.len() == buckets.columns.len()
                    && (aggs.iter().zip(&buckets.columns)).all(|(agg, column)| {
                        let fits = match (agg, column) {
                            (Agg::First | Agg::Last | Agg::Min | Agg::Max, Column::Selected(c)) => {
                                Some(c.len())
                            }
                            (Agg::Histogram { bins, .. }, Column::Histograms(c)) => {
                                (c.iter().all(|counts| counts.bins.len() == bins.count))
                                    .then_some(c.len())
                            }
                            (Agg::Cycles { .. }, Column::Cycles(c)) => Some(c.len()),
                            (Agg::Outside { .. }, Column::Lists(c)) => Some(c.len()),
                            (
                                Agg::Count
                                | Agg::Gap
                                | Agg::Mean(_)
                                | Agg::Rms(_)
                                | Agg::StdDev(_)
                                | Agg::Quantile(_)
                                | Agg::MinAbove(_)
                                | Agg::MaxBelow(_),
                                Column::Values(c),
                            ) => Some(c.len()),
                            _ => None,
                        };
                        fits.is_some() && fits == len
                    })
            }
            _ => false,
        }
    }
}

/// The type of an answer a chain gives: [`Answer`], [`Buckets`], [`Sample`], [`Runs`],
/// the points of a join, the time of a match or [`Rows`].
pub trait Reply: Sized + sealed::Sealed {}

mod sealed {
    use super::{Answer, Buckets, Rows, Runs, Sample};

    pub trait Sealed: Sized {
        /// The reply in `answer`, `None` if it holds another.
        fn take(answer: Answer) -> Option<Self>;
    }

    impl Sealed for Answer {
        fn take(answer: Answer) -> Option<Self> {
            Some(answer)
        }
    }

    impl Sealed for Buckets {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Buckets(buckets) => Some(buckets),
                _ => None,
            }
        }
    }

    impl Sealed for Sample {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Sample(sample) => Some(sample),
                _ => None,
            }
        }
    }

    impl Sealed for Runs {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Runs(runs) => Some(runs),
                _ => None,
            }
        }
    }

    impl Sealed for Vec<[f64; 2]> {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Points(points) => Some(points),
                _ => None,
            }
        }
    }

    impl Sealed for u64 {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Hit(time) => Some(time),
                _ => None,
            }
        }
    }

    impl Sealed for Rows {
        fn take(answer: Answer) -> Option<Self> {
            match answer {
                Answer::Rows(rows) => Some(rows),
                _ => None,
            }
        }
    }
}

impl Reply for Answer {}
impl Reply for Buckets {}
impl Reply for Sample {}
impl Reply for Runs {}
impl Reply for Vec<[f64; 2]> {}
impl Reply for u64 {}
impl Reply for Rows {}

#[cfg(test)]
mod tests;
