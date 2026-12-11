//! How the in-memory store answers a [`Query`]: from the columns of its traces, read
//! by row, and whole groups of rows from their summaries.

use super::aggregate::{Cycles, HYSTERESIS, Histogram, outside};
use super::answer::{Answer, Buckets, Column, Counts, Datum, Rows, Run, Runs, Sample};
use super::select::{Agg, Bins, Every, Fill, Match, Pick, Query, Select, Weight};
use crate::store::blocks::Blocks;
use crate::store::digest::{DELTA, Digest};
use crate::store::numbers::{BLOCK, Fold, Labels, Number, Numbers, Summary};
use crate::store::time_base::seconds_since;
use crate::store::traces::{Samples, Strings, Traces};
use crate::store::triggers::{Edge, State};
use std::ops::Range;

/// The answer to `query` of `traces`, `None` for a path they do not hold, a sample at a
/// time where there is none and a step of 0.
pub(crate) fn answer(traces: &Traces, query: &Query<'_>) -> Option<Answer> {
    let held = Held::of(traces, query.path)?;
    match query.select {
        Select::Buckets { every, aggs, fill } => {
            let buckets = held.buckets(query.range, every, aggs, fill)?;
            Some(Answer::Buckets(buckets))
        }
        Select::At { time, pick } => held.at(query.range, time, pick).map(Answer::Sample),
        Select::Runs { min_width, limit } => {
            Some(Answer::Runs(held.runs(query.range, min_width, limit)))
        }
        Select::Join { y, max_points } => {
            let y = Held::of(traces, y)?;
            held.join(&y, query.range, max_points).map(Answer::Points)
        }
        Select::Find(condition) => {
            let labels = traces.labels(query.path);
            held.find(query.range, condition, labels).map(Answer::Hit)
        }
        Select::Raw { limit } => Some(Answer::Rows(held.raw(query.range, limit))),
    }
}

/// The sample at `row` of the trace at `path` as it is, for tests.
#[cfg(test)]
pub(crate) fn sample_of(traces: &Traces, path: &str, row: usize) -> Sample {
    Held::of(traces, path)
        .expect("a trace at the path")
        .sample(row)
}

/// The rows of a trace as a query reads them.
struct Held<'a> {
    times: &'a Blocks<u64>,
    values: Values<'a>,
    /// The lanes asked for: all elements of an array, or the one of an element.
    lanes: Range<usize>,
    /// Whether all elements of an array trace are asked for.
    array: bool,
}

/// The values of a trace by their kind.
enum Values<'a> {
    Nulls,
    Numbers(&'a Numbers),
    Strings(&'a Strings),
}

impl<'a> Held<'a> {
    /// The trace or element at `path`, `None` if `traces` do not hold it.
    fn of(traces: &'a Traces, path: &str) -> Option<Self> {
        let (trace, element) = traces.resolve(path)?;
        let (values, lanes) = match (trace.samples, element) {
            (Samples::Empty(_), _) => (Values::Nulls, 0..1),
            (Samples::Numbers(numbers), _) => (Values::Numbers(numbers), 0..1),
            (Samples::Strings(strings), _) => (Values::Strings(strings), 0..1),
            (Samples::Arrays { elements, .. }, None) => {
                (Values::Numbers(elements), 0..elements.lanes())
            }
            (Samples::Arrays { elements, .. }, Some(lane)) => {
                (Values::Numbers(elements), lane..lane + 1)
            }
        };
        Some(Held {
            times: trace.timestamps,
            values,
            lanes,
            array: matches!(trace.samples, Samples::Arrays { .. }) && element.is_none(),
        })
    }

    fn buckets(
        &self,
        range: (u64, u64),
        every: Every,
        aggs: &[Agg],
        fill: Fill,
    ) -> Option<Buckets> {
        let cuts = Cuts::new(every, range)?;
        let mut buckets = Buckets {
            starts: Vec::new(),
            lanes: self.lanes.len(),
            columns: (aggs.iter())
                .map(|agg| match agg {
                    Agg::First | Agg::Last | Agg::Min | Agg::Max => Column::Selected(Vec::new()),
                    Agg::Histogram { .. } => Column::Histograms(Vec::new()),
                    Agg::Cycles { .. } => Column::Cycles(Vec::new()),
                    Agg::Outside { .. } => Column::Lists(Vec::new()),
                    Agg::Count
                    | Agg::Gap
                    | Agg::Mean(_)
                    | Agg::Rms(_)
                    | Agg::StdDev(_)
                    | Agg::Quantile(_)
                    | Agg::MinAbove(_)
                    | Agg::MaxBelow(_) => Column::Values(Vec::new()),
                })
                .collect(),
        };
        let (first, end) = (
            self.times.lower_bound(range.0),
            self.times.upper_bound(range.1),
        );
        // rows per ns, to guess where a bucket starts: few steps where samples are even
        let (density, from) = match end > first {
            true => {
                let from = self.times[first];
                let span = self.times[end - 1] - from + 1;
                ((end - first) as f64 / span as f64, from)
            }
            false => (0.0, 0),
        };
        // the rows of all buckets first, each sought from its guess alone, so that the
        // misses of many buckets overlap; then their aggregates
        let mut spans = Vec::new();
        let (mut cut, mut start, mut row) = (cuts.cut(0), range.0, first);
        while cut.index < cuts.count {
            let after = cuts.next(cut);
            let last = after.index == cuts.count;
            let stop = if last { range.1 } else { cuts.start(after) };
            if fill == Fill::None {
                if row == end {
                    break;
                }
                // over the empty buckets to the one of the next sample
                if !last && self.times[row] >= stop {
                    cut = cuts.cut(cuts.index(self.times[row]));
                    start = cuts.start(cut);
                    continue;
                }
            }
            let next = match last {
                true => end,
                false => {
                    let ahead = (stop.saturating_sub(from) as f64 * density) as usize;
                    (self.times).gallop(first.saturating_add(ahead).min(end), stop)
                }
            };
            spans.push(((start, stop), next));
            (cut, start, row) = (after, stop, next);
        }
        let mut row = first;
        for (span, next) in spans {
            buckets.starts.push(span.0);
            for lane in self.lanes.clone() {
                if row == next {
                    let previous = row.checked_sub(1).filter(|_| fill == Fill::Previous);
                    self.push_empty(&mut buckets.columns, aggs, previous, lane);
                } else {
                    self.push(&mut buckets.columns, aggs, (row..next, span), lane);
                }
            }
            row = next;
        }
        Some(buckets)
    }

    /// Pushes the aggregates of `rows` in `lane` to their columns, of a bucket over
    /// `span`, its start and the time it ends at.
    fn push(
        &self,
        columns: &mut [Column],
        aggs: &[Agg],
        (rows, span): (Range<usize>, (u64, u64)),
        lane: usize,
    ) {
        let fold = self.fold(rows.clone(), lane);
        // the mean and the variance by count and by time, each taken once
        let mut moments = [None; 2];
        let mut moment = |weight: Weight| {
            *moments[weight as usize]
                .get_or_insert_with(|| self.moments(rows.clone(), lane, weight, span))
        };
        // one digest for all quantiles
        let mut digest = None;
        for (agg, column) in aggs.iter().zip(columns) {
            match (agg, column) {
                (Agg::Count, Column::Values(values)) => values.push(fold.count as f64),
                (Agg::Gap, Column::Values(values)) => values.push(fold.gaps as f64),
                (Agg::First | Agg::Last, Column::Selected(selected)) => {
                    let last = matches!(agg, Agg::Last);
                    let found = (self.numbers())
                        .and_then(|numbers| numbers.first(lane, rows.clone(), last));
                    selected.push(found.and_then(|found| self.found(found, lane)));
                }
                (Agg::Min, Column::Selected(selected)) => {
                    selected.push(self.found(fold.min, lane));
                }
                (Agg::Max, Column::Selected(selected)) => {
                    selected.push(self.found(fold.max, lane));
                }
                (Agg::Mean(weight), Column::Values(values)) => {
                    values.push(moment(*weight).map_or(f64::NAN, |(mean, _)| mean));
                }
                (Agg::Rms(weight), Column::Values(values)) => values.push(
                    moment(*weight)
                        .map_or(f64::NAN, |(mean, variance)| (variance + mean * mean).sqrt()),
                ),
                (Agg::StdDev(weight), Column::Values(values)) => {
                    values.push(moment(*weight).map_or(f64::NAN, |(_, variance)| variance.sqrt()));
                }
                (Agg::Quantile(q), Column::Values(values)) => {
                    let digest = digest.get_or_insert_with(|| match self.numbers() {
                        Some(numbers) => numbers.digest(lane, rows.clone()),
                        None => Digest::of(DELTA, [], std::iter::empty()),
                    });
                    values.push(digest.quantile(*q));
                }
                (Agg::MinAbove(bound), Column::Values(values)) => {
                    values.push(self.nearest(rows.clone(), lane, *bound, false));
                }
                (Agg::MaxBelow(bound), Column::Values(values)) => {
                    values.push(self.nearest(rows.clone(), lane, *bound, true));
                }
                (
                    Agg::Outside {
                        low,
                        high,
                        resolution,
                    },
                    Column::Lists(lists),
                ) => {
                    // a group within the bounds has none outside
                    let pieces = (self.numbers().into_iter())
                        .flat_map(|numbers| numbers.pieces(lane, rows.clone()))
                        .filter(|(_, summary)| {
                            summary.is_none_or(|s| s.min < *low || s.max > *high)
                        });
                    let values = pieces.flat_map(|(piece, _)| self.finite(piece, lane));
                    lists.push(outside(values, (*low, *high), *resolution));
                }
                (Agg::Histogram { bins, within }, Column::Histograms(histograms)) => {
                    histograms.push(self.histogram(rows.clone(), lane, bins, *within));
                }
                (Agg::Cycles { linear }, Column::Cycles(column)) => {
                    column.push(self.cycles(rows.clone(), lane, span, &fold, *linear));
                }
                _ => unreachable!("the column of an aggregate is made for it"),
            }
        }
    }

    /// Pushes an empty bucket of `lane` to the columns: the sample at `previous` as it
    /// is with counts of 0 and the moments of its value alone, or nulls.
    fn push_empty(
        &self,
        columns: &mut [Column],
        aggs: &[Agg],
        previous: Option<usize>,
        lane: usize,
    ) {
        let value = previous.map_or(f64::NAN, |row| self.float(row, lane));
        let value = Some(value).filter(|value| value.is_finite());
        for (agg, column) in aggs.iter().zip(columns) {
            match (agg, column) {
                (Agg::Mean(_), Column::Values(values)) => values.push(value.unwrap_or(f64::NAN)),
                (Agg::Rms(_), Column::Values(values)) => {
                    values.push(value.map_or(f64::NAN, f64::abs));
                }
                (Agg::StdDev(_), Column::Values(values)) => {
                    values.push(value.map_or(f64::NAN, |_| 0.0));
                }
                (Agg::Quantile(_), Column::Values(values)) => {
                    values.push(value.unwrap_or(f64::NAN))
                }
                (Agg::MinAbove(bound), Column::Values(values)) => {
                    let above = value.filter(|value| value >= bound);
                    values.push(above.unwrap_or(f64::NAN));
                }
                (Agg::MaxBelow(bound), Column::Values(values)) => {
                    let below = value.filter(|value| value <= bound);
                    values.push(below.unwrap_or(f64::NAN));
                }
                (_, Column::Values(values)) => values.push(previous.map_or(f64::NAN, |_| 0.0)),
                (_, Column::Lists(lists)) => lists.push(Vec::new()),
                (_, Column::Selected(selected)) => selected.push(self.selected(previous, lane)),
                (Agg::Histogram { bins, .. }, Column::Histograms(histograms)) => {
                    histograms.push(Histogram::new(bins, None).counts());
                }
                (_, Column::Histograms(_)) => unreachable!("a histogram is made for its bins"),
                (_, Column::Cycles(cycles)) => cycles.push(None),
            }
        }
    }

    /// The value of the sample before `row` in `lane` and the time in nanoseconds it
    /// holds into `(start, stop)`, if it is finite and holds for some time.
    fn held(&self, row: usize, lane: usize, (start, stop): (u64, u64)) -> Option<(f64, u64)> {
        let next = *self.times.get(row)?;
        let value = self.float(row.checked_sub(1)?, lane);
        let held = next.min(stop).saturating_sub(start);
        (value.is_finite() && held > 0).then_some((value, held))
    }

    /// The mean and the variance of the finite values of `rows` in `lane` by `weight`,
    /// of a bucket over `span`, `None` without one.
    fn moments(
        &self,
        rows: Range<usize>,
        lane: usize,
        weight: Weight,
        span: (u64, u64),
    ) -> Option<(f64, f64)> {
        let numbers = self.numbers()?;
        let [by_count, mut by_time] = numbers.sums(self.times, lane, rows.clone(), span.1);
        if weight == Weight::Count {
            return by_count.mean_variance();
        }
        if let Some((value, held)) = self.held(rows.start, lane, span) {
            by_time.add(value, held as f64);
        }
        match by_time.weight > 0.0 {
            true => by_time.mean_variance(),
            false => by_count.mean_variance(),
        }
    }

    /// The cycles of `rows` in `lane` across the middle of their lowest and highest
    /// value in `fold` and of the sample held into the bucket over `span`, from that
    /// sample to the one after the bucket.
    fn cycles(
        &self,
        rows: Range<usize>,
        lane: usize,
        span: (u64, u64),
        fold: &Fold,
        linear: bool,
    ) -> Option<(f64, f64)> {
        let held = self.held(rows.start, lane, span).map(|(value, _)| value);
        let min = held.map_or(fold.min.0, |held| held.min(fold.min.0));
        let max = held.map_or(fold.max.0, |held| held.max(fold.max.0));
        // finite or infinite without values, never NaN
        if max <= min {
            return None;
        }
        let first = rows.start.saturating_sub(1);
        let end = (rows.end + 1).min(self.times.len());
        let (mid, hysteresis) = ((min + max) / 2.0, (max - min) * HYSTERESIS);
        let length = seconds_since(span.0, span.1);
        let mut cycles = Cycles::new(mid, hysteresis, span.0, length, linear);
        let numbers = self.numbers()?;
        for (mut piece, summary) in numbers.pieces(lane, first..end) {
            // a group on one side of the middle crosses it at its first row only, and
            // then reads its last row alone
            if let Some(summary) = summary.filter(|summary| summary.gaps == 0) {
                cycles.add(self.times[piece.start], numbers.value(piece.start, lane));
                piece.start += 1;
                if cycles.pass((summary.min, summary.max)) {
                    piece.start = piece.end - 1;
                }
            }
            let timed = numbers.timed(self.times, lane, piece);
            timed.for_each(|(time, value)| cycles.add(time, value));
        }
        cycles.cycles()
    }

    /// The histogram of `rows` in `lane`. A whole group below or above `within` or in
    /// one bin is counted by its summary.
    fn histogram(
        &self,
        rows: Range<usize>,
        lane: usize,
        bins: &Bins,
        within: Option<(f64, f64)>,
    ) -> Counts {
        let mut histogram = Histogram::new(bins, within);
        let Some(numbers) = self.numbers() else {
            return histogram.counts();
        };
        // the rows before the group counted next, read in one pass
        let mut from = rows.start;
        for (piece, summary) in numbers.pieces(lane, rows.clone()) {
            let Some(summary) = summary.filter(|summary| summary.gaps == 0) else {
                continue;
            };
            let extremes = (summary.min, summary.max);
            if histogram.fits(extremes) {
                (numbers.lane(lane, from..piece.start)).for_each(|value| histogram.add(value));
                histogram.add_all(BLOCK, extremes, numbers.counted(piece.start, lane));
                from = piece.end;
            }
        }
        (numbers.lane(lane, from..rows.end)).for_each(|value| histogram.add(value));
        histogram.counts()
    }

    /// The lowest finite value of `rows` in `lane` at or above `bound`, or the highest
    /// at or below it if `below`, NaN without one. A whole group on one side of `bound`
    /// is passed over or gives its lowest or highest.
    fn nearest(&self, rows: Range<usize>, lane: usize, bound: f64, below: bool) -> f64 {
        let Some(numbers) = self.numbers() else {
            return f64::NAN;
        };
        // mirrored for `below`, so that the lowest above is sought
        let sign = if below { -1.0 } else { 1.0 };
        let bound = sign * bound;
        let pieces = numbers.pieces(lane, rows).filter_map(|(piece, summary)| {
            let extremes = summary.map(|summary| match below {
                false => (summary.min, summary.max),
                true => (-summary.max, -summary.min),
            });
            match extremes {
                Some((_, max)) if max < bound => None,
                Some((min, _)) if min >= bound => Some(min),
                _ => (numbers.lane(lane, piece).map(|value| sign * value))
                    .filter(|value| value.is_finite() && *value >= bound)
                    .reduce(f64::min),
            }
        });
        pieces
            .reduce(f64::min)
            .map_or(f64::NAN, |nearest| sign * nearest)
    }

    /// The finite values of `rows` in `lane`, the others, and the lowest and highest.
    fn fold(&self, rows: Range<usize>, lane: usize) -> Fold {
        match self.values {
            Values::Nulls => Fold {
                gaps: rows.len(),
                ..Fold::NONE
            },
            Values::Numbers(numbers) => numbers.fold(lane, rows),
            Values::Strings(strings) => {
                let count = rows
                    .clone()
                    .filter(|&row| strings.get(row).is_some())
                    .count();
                Fold {
                    count,
                    gaps: rows.len() - count,
                    ..Fold::NONE
                }
            }
        }
    }

    /// The finite values of `rows` in `lane`.
    fn finite(&self, rows: Range<usize>, lane: usize) -> impl Iterator<Item = f64> {
        self.floats(rows, lane).filter(|value| value.is_finite())
    }

    /// The numbers of `rows` in `lane`, none for nulls and texts, read a block at a
    /// time: walk them with `fold` or `for_each`, which iterate the blocks inside.
    fn floats(&self, rows: Range<usize>, lane: usize) -> impl Iterator<Item = f64> {
        (self.numbers().into_iter()).flat_map(move |numbers| numbers.lane(lane, rows.clone()))
    }

    fn numbers(&self) -> Option<&'a Numbers> {
        match self.values {
            Values::Numbers(numbers) => Some(numbers),
            Values::Nulls | Values::Strings(_) => None,
        }
    }

    /// The number of `lane` at `row`, NaN for a null or a text.
    fn float(&self, row: usize, lane: usize) -> f64 {
        match self.values {
            Values::Numbers(numbers) => numbers.value(row, lane),
            Values::Nulls | Values::Strings(_) => f64::NAN,
        }
    }

    /// The number of `lane` at `row`, `None` for a text.
    fn number(&self, row: usize, lane: usize) -> Option<Number> {
        match self.values {
            Values::Nulls => Some(Number::Null),
            Values::Numbers(numbers) => Some(numbers.get(row, lane)),
            Values::Strings(_) => None,
        }
    }

    /// The sample at `row` in `lane` with its time, `None` for none or a text.
    fn selected(&self, row: Option<usize>, lane: usize) -> Option<(u64, Number)> {
        let row = row?;
        Some((self.times[row], self.number(row, lane)?))
    }

    /// The sample of a value found in `lane`, `(value, row)`, e.g. the lowest of a
    /// fold, without reading the value again; `None` unless it is finite.
    fn found(&self, (value, row): (f64, usize), lane: usize) -> Option<(u64, Number)> {
        let numbers = self.numbers().filter(|_| value.is_finite())?;
        Some((self.times[row], numbers.number(value, row, lane)))
    }

    fn at(&self, (start, stop): (u64, u64), time: u64, pick: Pick) -> Option<Sample> {
        let row = match pick {
            Pick::AtOrBefore => self.times.upper_bound(time).checked_sub(1),
            Pick::AtOrAfter => {
                Some(self.times.lower_bound(time)).filter(|&row| row < self.times.len())
            }
            Pick::Nearest => self.times.closest(time),
        }?;
        (start..=stop)
            .contains(&self.times[row])
            .then(|| self.sample(row))
    }

    /// The runs of equal values in `[start, stop]`, the first `limit`. Neighbouring runs
    /// narrower than `min_width` merge into one without a value; a single narrow one
    /// keeps its value, so that short pulses stay visible.
    fn runs(&self, (start, stop): (u64, u64), min_width: u64, limit: usize) -> Runs {
        let (mut row, end) = (self.times.lower_bound(start), self.times.upper_bound(stop));
        let (mut runs, mut more_from) = (Vec::<Run>::new(), None);
        // whether the last run is narrow or made of narrow runs
        let mut last_narrow = false;
        while row < end {
            let next = self.change(row, row + 1..end);
            let (time, until) = (self.times[row], self.times.get(next).copied());
            // a run of nulls is a gap, which no run merges across
            let narrow = !self.is_null(row) && until.unwrap_or(stop) - time < min_width;
            let full = runs.len() == limit;
            match runs.last_mut() {
                Some(last) if narrow && last_narrow => {
                    last.end = until;
                    last.value = None;
                }
                _ if full => {
                    more_from = Some(time);
                    break;
                }
                _ => runs.push(Run {
                    start: time,
                    end: until,
                    value: Some(self.sample(row).value),
                }),
            }
            (row, last_narrow) = (next, narrow);
        }
        Runs { runs, more_from }
    }

    /// The first row of `rows` whose value differs from the one of `row`, else their
    /// end. A whole group of one value is told by its first row.
    fn change(&self, row: usize, rows: Range<usize>) -> usize {
        let differs = |next: &usize| !self.same(row, *next);
        let found = match self.values {
            Values::Nulls => None,
            Values::Numbers(numbers) => {
                let mut pieces = numbers.pieces(self.lanes.start, rows.clone());
                pieces.find_map(|(mut piece, summary)| {
                    if summary.is_some() && numbers.uniform(piece.start, self.lanes.clone()) {
                        piece.end = piece.start + 1;
                    }
                    piece.find(differs)
                })
            }
            Values::Strings(strings) => strings.telling(rows.clone()).find(differs),
        };
        found.unwrap_or(rows.end)
    }

    /// Whether the rows `a` and `b` hold the same value in all lanes, also both null.
    fn same(&self, a: usize, b: usize) -> bool {
        match self.values {
            Values::Nulls => true,
            Values::Numbers(numbers) => {
                (self.lanes.clone()).all(|lane| numbers.get(a, lane) == numbers.get(b, lane))
            }
            Values::Strings(strings) => strings.same(a, b),
        }
    }

    /// Whether `row` is null in all lanes.
    fn is_null(&self, row: usize) -> bool {
        match self.values {
            Values::Strings(strings) => strings.get(row).is_none(),
            _ => (self.lanes.clone()).all(|lane| self.number(row, lane) == Some(Number::Null)),
        }
    }

    /// The samples of `y` in `[start, stop]` paired with this value current at each,
    /// every n-th of more than `max_points` with the newest; `None` unless both are
    /// numbers of one lane.
    fn join(
        &self,
        y: &Held<'_>,
        (start, stop): (u64, u64),
        max_points: usize,
    ) -> Option<Vec<[f64; 2]>> {
        let numbers = |held: &Held<'_>| !held.array && matches!(held.values, Values::Numbers(_));
        if !numbers(self) || !numbers(y) {
            return None;
        }
        let (first, end) = (y.times.lower_bound(start), y.times.upper_bound(stop));
        // every `step`th counted back from the newest
        let step = (end - first).div_ceil(max_points.max(1)).max(1);
        let first = first + (end - first).saturating_sub(1) % step;
        // the number of samples of x at or before the current sample of y
        let mut x_count = (y.times.get(first)).map_or(0, |&t| self.times.upper_bound(t));
        let points = (first..end).step_by(step).take(max_points).map(|row| {
            let t = y.times[row];
            while x_count < self.times.len() && self.times[x_count] <= t {
                x_count += 1;
            }
            let x = x_count.checked_sub(1).map_or(f64::NAN, |x| self.value(x));
            [x, y.value(row)]
        });
        Some(points.collect())
    }

    /// The time of the first sample in `[start, stop]` that matches `condition`, a text
    /// state also by the `labels` of a number; `None` without one and for a whole array.
    fn find(
        &self,
        (start, stop): (u64, u64),
        condition: &Match,
        labels: Option<&Labels>,
    ) -> Option<u64> {
        if self.array {
            return None;
        }
        let mut rows = self.times.lower_bound(start)..self.times.upper_bound(stop);
        let lane = self.lanes.start;
        let row = match condition {
            Match::Crosses {
                level,
                edge,
                before: dropped,
            } => {
                // nulls and texts cross no level
                let numbers = self.numbers()?;
                // a crossing at the start comes from the last number before the range;
                // a group without a finite value is passed over by its summary
                let finite_in = |(_, summary): &(_, Option<&Summary>)| {
                    summary.is_none_or(|summary| usize::from(summary.gaps) < BLOCK)
                };
                let mut before = (numbers.pieces(lane, 0..rows.start).rev())
                    .filter(finite_in)
                    .find_map(|(piece, _)| {
                        let mut values = piece.rev().map(|row| numbers.value(row, lane));
                        values.find(|value| !value.is_nan())
                    })
                    .or(*dropped);
                numbers.pieces(lane, rows).find_map(|(mut piece, summary)| {
                    // a group of numbers crosses where it reaches the level from the
                    // other side, within it or from the number before it
                    if let Some(summary) = summary.filter(|summary| summary.gaps == 0) {
                        let (min, max) = (summary.min, summary.max);
                        let crosses = match edge {
                            Edge::Rising => {
                                max >= *level
                                    && (min < *level || before.is_some_and(|b| b < *level))
                            }
                            Edge::Falling => {
                                min <= *level
                                    && (max > *level || before.is_some_and(|b| b > *level))
                            }
                        };
                        if !crosses {
                            before = Some(numbers.value(piece.end - 1, lane));
                            return None;
                        }
                    }
                    piece.find(|&row| {
                        let value = numbers.value(row, lane);
                        if value.is_nan() {
                            return false;
                        }
                        let crossed = before.is_some_and(|before| match edge {
                            Edge::Rising => before < *level && value >= *level,
                            Edge::Falling => before > *level && value <= *level,
                        });
                        before = Some(value);
                        crossed
                    })
                })
            }
            Match::Equals(State::Number(number)) => {
                // nulls and texts equal no number
                let numbers = self.numbers()?;
                numbers.pieces(lane, rows).find_map(|(mut piece, summary)| {
                    // a group holds no finite number beyond its lowest and highest
                    let beyond = |summary: &Summary| !(summary.min..=summary.max).contains(number);
                    if number.is_finite() && summary.is_some_and(beyond) {
                        return None;
                    }
                    piece.find(|&row| numbers.value(row, lane) == *number)
                })
            }
            Match::Equals(State::Text(text)) => match self.values {
                Values::Strings(strings) => {
                    (strings.telling(rows)).find(|&row| strings.get(row) == Some(text.as_str()))
                }
                _ => {
                    let labels = labels?;
                    rows.find(|&row| {
                        let number = self.number(row, self.lanes.start);
                        number.and_then(|number| number.label(labels)) == Some(text.as_str())
                    })
                }
            },
        }?;
        Some(self.times[row])
    }

    /// The number of `row` in the first lane, NaN for a null.
    fn value(&self, row: usize) -> f64 {
        self.float(row, self.lanes.start)
    }

    /// The samples of `[start, stop]`, the first `limit`, and where to go on from.
    fn raw(&self, (start, stop): (u64, u64), limit: usize) -> Rows {
        let (first, end) = (self.times.lower_bound(start), self.times.upper_bound(stop));
        let mut cut = end.min(first.saturating_add(limit));
        let more_from = (cut < end).then(|| {
            let next = self.times[cut];
            // a time goes whole to the next answer, unless it fills this one
            match self.times.lower_bound(next).max(first) {
                first_of_next if first_of_next > first => {
                    cut = first_of_next;
                    next
                }
                _ => next.saturating_add(1),
            }
        });
        Rows {
            samples: (first..cut).map(|row| self.sample(row)).collect(),
            more_from,
        }
    }

    /// The sample at `row` as it is.
    fn sample(&self, row: usize) -> Sample {
        let number = |lane| self.number(row, lane).unwrap_or(Number::Null);
        let value = match self.values {
            Values::Strings(strings) => strings
                .get(row)
                .map_or(Datum::Number(Number::Null), |text| Datum::Text(text.into())),
            _ if self.array => Datum::Array(self.lanes.clone().map(number).collect()),
            _ => Datum::Number(number(self.lanes.start)),
        };
        Sample {
            time: self.times[row],
            value,
        }
    }
}

/// Where the buckets of a range start: the `i`th at `a + i·width / parts − lead`, the
/// first at `a`. `lead` is how far the first bucket of a step starts before `a`.
struct Cuts {
    a: u64,
    lead: u128,
    width: u128,
    parts: u128,
    count: u128,
    /// `width / parts` and its remainder, which carry a cut to the next.
    step: (u128, u128),
}

/// The `index`th cut, `index·width` as `quotient·parts + remainder`.
#[derive(Clone, Copy)]
struct Cut {
    index: u128,
    quotient: u128,
    remainder: u128,
}

impl Cuts {
    /// The buckets of `every` over `[a, b]`, `None` for `a > b` or a step of 0.
    fn new(every: Every, (a, b): (u64, u64)) -> Option<Self> {
        let span = u128::from(b.checked_sub(a)?) + 1;
        let cuts = |lead, width, parts, count| Cuts {
            a,
            lead,
            width,
            parts,
            count,
            step: (width / parts, width % parts),
        };
        Some(match every {
            Every::All => cuts(0, span, 1, 1),
            // at most one bucket per nanosecond, so that the starts differ
            Every::Count(count) => {
                let count = (count as u128).min(span);
                cuts(0, span, count.max(1), count)
            }
            Every::Step { step: 0, .. } => return None,
            Every::Step { step, offset } => {
                let lead = (i128::from(a) - i128::from(offset)).rem_euclid(step.into()) as u128;
                let step = u128::from(step);
                cuts(lead, step, 1, (span - 1 + lead) / step + 1)
            }
        })
    }

    /// The `index`th cut.
    fn cut(&self, index: u128) -> Cut {
        let product = index * self.width;
        Cut {
            index,
            quotient: product / self.parts,
            remainder: product % self.parts,
        }
    }

    /// The cut after `cut`, without a division.
    fn next(&self, cut: Cut) -> Cut {
        let (quotient, remainder) = (cut.quotient + self.step.0, cut.remainder + self.step.1);
        let carry = remainder >= self.parts;
        Cut {
            index: cut.index + 1,
            quotient: quotient + u128::from(carry),
            remainder: remainder - if carry { self.parts } else { 0 },
        }
    }

    /// The start of the bucket at `cut`.
    fn start(&self, cut: Cut) -> u64 {
        (u128::from(self.a) + cut.quotient.saturating_sub(self.lead)) as u64
    }

    /// The bucket of the time `t` in the range.
    fn index(&self, t: u64) -> u128 {
        ((u128::from(t - self.a) + self.lead + 1) * self.parts).div_ceil(self.width) - 1
    }
}

#[cfg(test)]
mod tests;
