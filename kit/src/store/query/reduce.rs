//! The aggregates that take a pass over the values of a range: the sums of the mean,
//! RMS and standard deviation, the histogram and the cycles across a level, and these
//! over the numbers a store hands over.
// the MCP server without the widgets takes the moments and the quantiles only
#![cfg_attr(not(feature = "widgets"), allow(dead_code))]

use super::{Bins, Counts, Pick, Store, checked};
use crate::store::time_base::seconds_since;

/// How far above and below the mid level a signal must go to count as high or low, as
/// a fraction of its peak-to-peak range, so that noise around the mid level makes no
/// edges.
pub(crate) const HYSTERESIS: f64 = 0.1;

/// Sums of weighted values less the first one, which keeps the sum of squares precise
/// for values far from zero.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sums {
    shift: Option<f64>,
    pub(crate) weight: f64,
    values: f64,
    squares: f64,
}

impl Sums {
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

    pub(crate) fn counts(mut self) -> Counts {
        if let Some((mean, variance)) = self.sums.mean_variance() {
            self.counts.mean = Some(mean);
            self.counts.std_dev = Some(variance.sqrt());
        }
        self.counts
    }
}

/// Values put in order only as far as their quantiles need: a quantile selects its
/// rank within the stretch between the ranks placed before, so that a few quantiles
/// cost no sort of all values.
pub(crate) struct Ranked {
    values: Vec<f64>,
    /// The ranks in place, ascending.
    placed: Vec<usize>,
}

impl Ranked {
    pub(crate) fn new(values: Vec<f64>) -> Self {
        Self {
            values,
            placed: Vec::new(),
        }
    }

    /// The `q` quantile as numpy's default (type 7): linear between the values of the
    /// ranks around `q·(n − 1)`, NaN without values; 0 and 1 give the lowest and the
    /// highest, also beyond them.
    pub(crate) fn quantile(&mut self, q: f64) -> f64 {
        let Some(last) = self.values.len().checked_sub(1) else {
            return f64::NAN;
        };
        let at = last as f64 * q.clamp(0.0, 1.0);
        let below = at.floor() as usize;
        let fraction = at - below as f64;
        let end = self.place(below);
        let low = self.values[below];
        if fraction == 0.0 {
            return low;
        }
        // the next rank holds the lowest after `below`, up to the next rank placed
        let after = &self.values[below + 1..=end.min(last)];
        let next = after
            .iter()
            .fold(f64::INFINITY, |next, &value| next.min(value));
        low + fraction * (next - low)
    }

    /// The values, in the order the quantiles left them.
    pub(crate) fn values(&self) -> &[f64] {
        &self.values
    }

    /// Puts `rank` in place, and returns the next rank in place after it, else the
    /// number of values.
    fn place(&mut self, rank: usize) -> usize {
        let index = self.placed.partition_point(|&placed| placed < rank);
        if self.placed.get(index) != Some(&rank) {
            let start = index
                .checked_sub(1)
                .map_or(0, |before| self.placed[before] + 1);
            let end = self.placed.get(index).copied().unwrap_or(self.values.len());
            self.values[start..end].select_nth_unstable_by(rank - start, f64::total_cmp);
            self.placed.insert(index, rank);
        }
        let next = self.placed.get(index + 1).copied();
        next.unwrap_or(self.values.len())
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
            .then_some((self.length / self.full as f64, self.high / self.length))
    }
}

/// The sums of the finite numbers at `path` in `[start, stop]` by count, and by the
/// time each holds until the next sample, at most until `until`, with the one held into
/// the range from before it; the newest sample holds none. `None` without numbers.
pub(crate) fn moments(
    store: &dyn Store,
    path: &str,
    (start, stop): (u64, u64),
    until: u64,
) -> Option<[Sums; 2]> {
    let [mut by_count, mut by_time] = [Sums::default(); 2];
    let after = (stop.checked_add(1))
        .and_then(|time| store.at(path, time, Pick::AtOrAfter))
        .map_or(0, |sample| sample.time);
    let mut hold = |(time, value): (u64, f64), next: u64| {
        by_time.add(value, next.min(until).saturating_sub(time) as f64);
    };
    // a finite value with its time, which holds until the next sample
    let (mut holds, mut first) = (None, None);
    let scanned = checked::scan(store, path, (start, stop), &mut |times, values| {
        first = first.or(times.first().copied());
        for (&time, &value) in times.iter().zip(values) {
            if let Some(held) = holds.take() {
                hold(held, time);
            }
            if value.is_finite() {
                by_count.add(value, 1.0);
                holds = Some((time, value));
            }
        }
    });
    if let Some(held) = holds {
        hold(held, after);
    }
    // the sample before the range holds until the first one from its start on
    let before = start
        .checked_sub(1)
        .and_then(|time| store.at(path, time, Pick::AtOrBefore));
    let before = before.map(|sample| sample.value.number().as_f64());
    let held = first.unwrap_or(after).min(until).saturating_sub(start);
    if let Some(value) = before.filter(|value| value.is_finite() && held > 0) {
        by_time.add(value, held as f64);
    }
    scanned.then_some([by_count, by_time])
}

/// The cycles of the numbers at `path` in `[start, stop]` across the middle of `min`
/// and `max`, from the sample before the range to the one after it, see [`Cycles`];
/// `None` without a full cycle or numbers.
pub(crate) fn cycles(
    store: &dyn Store,
    path: &str,
    (start, stop): (u64, u64),
    (min, max): (f64, f64),
    linear: bool,
) -> Option<(f64, f64)> {
    if max <= min {
        return None;
    }
    let (mid, hysteresis) = ((min + max) / 2.0, (max - min) * HYSTERESIS);
    let length = seconds_since(start, stop);
    let mut cycles = Cycles::new(mid, hysteresis, start, length, linear);
    let timed = |sample: super::Sample| (sample.time, sample.value.number().as_f64());
    let before = start
        .checked_sub(1)
        .and_then(|time| store.at(path, time, Pick::AtOrBefore));
    let after = stop
        .checked_add(1)
        .and_then(|time| store.at(path, time, Pick::AtOrAfter));
    if let Some((time, value)) = before.map(timed) {
        cycles.add(time, value);
    }
    let scanned = checked::scan(store, path, (start, stop), &mut |times, values| {
        (times.iter().zip(values)).for_each(|(&time, &value)| cycles.add(time, value));
    });
    if let Some((time, value)) = after.map(timed) {
        cycles.add(time, value);
    }
    scanned.then(|| cycles.cycles()).flatten()
}

/// The finite numbers at `path` in `range` in the order of time, `None` without
/// numbers.
pub(crate) fn finite(store: &dyn Store, path: &str, range: (u64, u64)) -> Option<Vec<f64>> {
    let mut finite = Vec::new();
    let scanned = checked::scan(store, path, range, &mut |_, values| {
        finite.extend(values.iter().filter(|value| value.is_finite()));
    });
    scanned.then_some(finite)
}

/// The numbers at `path` in `range` counted in `bins`, see [`Histogram`]; none counted
/// without numbers.
pub(crate) fn histogram(
    store: &dyn Store,
    path: &str,
    range: (u64, u64),
    bins: &Bins,
    within: Option<(f64, f64)>,
) -> Counts {
    let mut histogram = Histogram::new(bins, within);
    checked::scan(store, path, range, &mut |_, values| {
        values.iter().for_each(|&value| histogram.add(value));
    });
    histogram.counts()
}

#[cfg(all(test, feature = "widgets"))]
mod tests;
