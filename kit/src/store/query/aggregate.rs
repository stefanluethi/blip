//! The aggregates of a bucket that take a pass over its values: the sums of the mean,
//! RMS and standard deviation, the histogram and the cycles across a level.

use super::answer::Counts;
use super::select::Bins;
use crate::store::time_base::seconds_since;

/// How far above and below the mid level a signal must go to count as high or low, as
/// a fraction of its peak-to-peak range, so that noise around the mid level makes no
/// edges.
pub(crate) const HYSTERESIS: f64 = 0.1;

/// Sums of weighted values less the first one, which keeps the sum of squares precise
/// for values far from zero.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sums {
    pub(crate) shift: Option<f64>,
    pub(crate) weight: f64,
    pub(crate) values: f64,
    pub(crate) squares: f64,
}

impl Sums {
    /// Adds the sums of other values, taken less their own first value.
    pub(crate) fn merge(&mut self, other: Sums) {
        let Some(shift) = other.shift else {
            return;
        };
        let apart = shift - *self.shift.get_or_insert(shift);
        self.squares += other.squares + apart * (2.0 * other.values + apart * other.weight);
        self.values += other.values + apart * other.weight;
        self.weight += other.weight;
    }

    pub(crate) fn add(&mut self, value: f64, weight: f64) {
        let value = value - *self.shift.get_or_insert(value);
        self.weight += weight;
        self.values += value * weight;
        self.squares += value * value * weight;
    }

    /// The mean and the variance of the values, `None` without a value.
    pub(crate) fn mean_variance(&self) -> Option<(f64, f64)> {
        let mean = self.values / self.weight;
        let variance = (self.squares / self.weight - mean * mean).max(0.0);
        Some((self.shift? + mean, variance))
    }
}

/// Counts `values` in `bins`, as [`Histogram`].
#[cfg(test)]
pub(crate) fn count(
    values: impl Iterator<Item = f64>,
    bins: &Bins,
    within: Option<(f64, f64)>,
) -> Counts {
    let mut histogram = Histogram::new(bins, within);
    // `for_each` walks the blocks of a column inside, faster than `next`
    values.for_each(|value| histogram.add(value));
    histogram.counts()
}

/// Values counted in bins, without NaN, which marks a null. Values outside `within`
/// and infinite ones are counted below or above instead.
pub(crate) struct Histogram<'a> {
    bins: &'a Bins,
    within: Option<(f64, f64)>,
    counts: Counts,
    /// The sums of the values in the bins.
    sums: Sums,
}

impl<'a> Histogram<'a> {
    pub(crate) fn new(bins: &'a Bins, within: Option<(f64, f64)>) -> Self {
        let counts = Counts {
            bins: vec![0; bins.count],
            ..Counts::default()
        };
        Self {
            bins,
            within,
            counts,
            sums: Sums::default(),
        }
    }

    pub(crate) fn add(&mut self, value: f64) {
        if value.is_nan() {
            return;
        }
        let (low, high) = match value.is_infinite() {
            true => (0.0, 0.0),
            false => self.within.unwrap_or((f64::MIN, f64::MAX)),
        };
        if value < low {
            self.counts.below += 1;
        } else if value > high {
            self.counts.above += 1;
        } else {
            self.counts.bins[self.bins.index(value)] += 1;
            self.sums.add(value, 1.0);
        }
    }

    /// Whether finite values from `min` to `max` lie all below or above `within` or in
    /// one bin, so that [`Histogram::add_all`] counts them without reading them.
    pub(crate) fn fits(&self, (min, max): (f64, f64)) -> bool {
        let (low, high) = self.within.unwrap_or((f64::MIN, f64::MAX));
        max < low
            || min > high
            || low <= min && max <= high && self.bins.index(min) == self.bins.index(max)
    }

    /// Counts `count` finite values from `min` to `max` that [`Histogram::fits`], with
    /// their `sums` in their bin.
    pub(crate) fn add_all(&mut self, count: usize, (min, max): (f64, f64), sums: Sums) {
        let (low, high) = self.within.unwrap_or((f64::MIN, f64::MAX));
        let count = count as u64;
        if max < low {
            self.counts.below += count;
        } else if min > high {
            self.counts.above += count;
        } else {
            self.counts.bins[self.bins.index(min)] += count;
            self.sums.merge(sums);
        }
    }

    pub(crate) fn counts(mut self) -> Counts {
        if let Some((mean, variance)) = self.sums.mean_variance() {
            self.counts.mean = Some(mean);
            self.counts.std_dev = Some(variance.sqrt());
        }
        self.counts
    }
}

/// The finite `values` below `low` and above `high` in ascending order, each kept only
/// at least `resolution` above the one kept before.
pub(crate) fn outside(
    values: impl Iterator<Item = f64>,
    (low, high): (f64, f64),
    resolution: f64,
) -> Vec<f64> {
    let mut outside = Vec::new();
    values.for_each(|value| {
        if value < low || value > high {
            outside.push(value);
        }
    });
    outside.sort_unstable_by(f64::total_cmp);
    let mut last = f64::NEG_INFINITY;
    outside.retain(|&value| {
        let keep = value > last && value - last >= resolution;
        if keep {
            last = value;
        }
        keep
    });
    outside
}

/// The cycles of a signal, taken in sample by sample: the average length of the full
/// cycles and the part of them that is high. An edge is where the curve crossed `mid`,
/// last before it went past `mid` by `hysteresis`, between `start` and `length`
/// seconds after it.
pub(crate) struct Cycles {
    mid: f64,
    hysteresis: f64,
    start: u64,
    length: f64,
    linear: bool,
    edges: Edges,
    high: Option<bool>,
    crossed: Option<f64>,
    /// The last sample, its time in seconds and its value.
    previous: Option<(f64, f64)>,
}

impl Cycles {
    pub(crate) fn new(mid: f64, hysteresis: f64, start: u64, length: f64, linear: bool) -> Self {
        Self {
            mid,
            hysteresis,
            start,
            length,
            linear,
            edges: Edges::default(),
            high: None,
            crossed: None,
            previous: None,
        }
    }

    pub(crate) fn add(&mut self, timestamp: u64, value: f64) {
        if !value.is_finite() {
            // a gap ends what came before
            (self.high, self.crossed, self.previous) = (None, None, None);
            self.edges.end_run();
            return;
        }
        let (mid, t) = (self.mid, seconds_since(self.start, timestamp));
        if let Some((previous_t, previous_value)) = self.previous
            && (previous_value < mid) != (value < mid)
        {
            self.crossed = Some(match self.linear {
                true => {
                    previous_t
                        + (mid - previous_value) / (value - previous_value) * (t - previous_t)
                }
                false => t,
            });
        }
        let now_high = if value >= mid + self.hysteresis {
            Some(true)
        } else if value <= mid - self.hysteresis {
            Some(false)
        } else {
            self.high
        };
        self.turn(now_high);
        self.previous = Some((t, value));
    }

    /// Takes in finite values from `min` to `max` between the last sample and the next
    /// without reading them, if all lie on the side of `mid` of the last one, so that
    /// none crosses it; else takes in nothing and returns `false`.
    pub(crate) fn pass(&mut self, (min, max): (f64, f64)) -> bool {
        let (mid, hysteresis) = (self.mid, self.hysteresis);
        let past = match (min >= mid, max < mid) {
            (true, _) => (max >= mid + hysteresis).then_some(true),
            (_, true) => (min <= mid - hysteresis).then_some(false),
            _ => return false,
        };
        self.turn(past.or(self.high));
        true
    }

    /// Goes high or low, `now_high`, with an edge where the curve crossed last.
    fn turn(&mut self, now_high: Option<bool>) {
        if let (Some(_), Some(rising), Some(at)) = (self.high, now_high, self.crossed)
            && self.high != now_high
            && (0.0..=self.length).contains(&at)
        {
            self.edges.add(at, rising);
        }
        self.high = now_high;
    }

    /// The average length of the full cycles and the part of them that is high, `None`
    /// without a full cycle.
    pub(crate) fn cycles(self) -> Option<(f64, f64)> {
        self.edges.cycles()
    }
}

/// The edges of a signal, summed up as they come, in runs between gaps.
#[derive(Default)]
struct Edges {
    /// The run under way.
    run: Option<Run>,
    /// How many full cycles the runs before had.
    full: usize,
    /// How long they were.
    length: f64,
    /// How long they were high.
    high: f64,
}

/// Edges without a gap between them, which rise and fall in turn.
struct Run {
    count: usize,
    first: f64,
    last: f64,
    /// The time of the last edge that ended a full cycle.
    cycle_end: f64,
    /// How long the full cycles were high.
    high: f64,
    /// How long the cycle under way was high so far.
    high_so_far: f64,
}

impl Edges {
    fn add(&mut self, at: f64, rising: bool) {
        let Some(run) = &mut self.run else {
            self.run = Some(Run {
                count: 1,
                first: at,
                last: at,
                cycle_end: at,
                high: 0.0,
                high_so_far: 0.0,
            });
            return;
        };
        run.count += 1;
        if !rising {
            // high since the edge before
            run.high_so_far += at - run.last;
        }
        run.last = at;
        // every other edge ends a full cycle
        if run.count % 2 == 1 {
            run.high += run.high_so_far;
            run.high_so_far = 0.0;
            run.cycle_end = at;
        }
    }

    /// Ends the run under way, at a gap.
    fn end_run(&mut self) {
        if let Some(run) = self.run.take() {
            self.full += (run.count - 1) / 2;
            self.length += run.cycle_end - run.first;
            self.high += run.high;
        }
    }

    /// The average length of the full cycles and the part of them that was high.
    fn cycles(mut self) -> Option<(f64, f64)> {
        self.end_run();
        (self.full > 0 && self.length > 0.0)
            .then(|| (self.length / self.full as f64, self.high / self.length))
    }
}
