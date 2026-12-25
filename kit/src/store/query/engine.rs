//! How the in-memory store answers the reads of [`Store`](super::Store): from the
//! columns of its traces, read by row, and whole groups of rows from their summaries.

use super::answer::{Datum, M4, Rows, Run, Runs, Sample};
use super::select::{Every, Pick};
use crate::store::blocks::Blocks;
use crate::store::numbers::{Fold, Number, Numbers};
use crate::store::traces::{Samples, Strings, Traces};
use std::ops::Range;

/// The sample at `row` of the trace at `path` as it is, for tests.
#[cfg(test)]
pub(crate) fn sample_of(traces: &Traces, path: &str, row: usize) -> Sample {
    Held::of(traces, path)
        .expect("a trace at the path")
        .sample(row)
}

/// A bucket: its start and the time it ends at, and the row after its samples.
type Span = ((u64, u64), usize);

/// The rows of a trace as the reads of the store take them.
pub(crate) struct Held<'a> {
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
    pub(crate) fn of(traces: &'a Traces, path: &str) -> Option<Self> {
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

    /// The buckets of `every` over `range`, each as its span and the row after its
    /// samples, with the first row of the range. `None` for a range that ends before it
    /// starts or a step of 0.
    fn spans(&self, range: (u64, u64), every: Every) -> Option<(usize, Vec<Span>)> {
        let cuts = Cuts::new(every, range)?;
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
        // misses of many buckets overlap; the caller then takes their aggregates
        let mut spans = Vec::new();
        let mut start = range.0;
        for index in 1..=cuts.count {
            let last = index == cuts.count;
            let stop = if last { range.1 } else { cuts.start(index) };
            let next = match last {
                true => end,
                false => {
                    let ahead = (stop.saturating_sub(from) as f64 * density) as usize;
                    (self.times).gallop(first.saturating_add(ahead).min(end), stop)
                }
            };
            spans.push(((start, stop), next));
            start = stop;
        }
        Some((first, spans))
    }

    /// The selectors and counts of each bucket of `every` over `range`, also of the
    /// empty ones.
    pub(crate) fn m4(&self, range: (u64, u64), every: Every) -> Option<M4> {
        let (mut row, spans) = self.spans(range, every)?;
        let lanes = self.lanes.len();
        let len = spans.len() * lanes;
        let mut m4 = M4 {
            starts: Vec::with_capacity(spans.len()),
            lanes,
            first: Vec::with_capacity(len),
            min: Vec::with_capacity(len),
            max: Vec::with_capacity(len),
            last: Vec::with_capacity(len),
            count: Vec::with_capacity(len),
            gaps: Vec::with_capacity(len),
        };
        for (span, next) in spans {
            m4.starts.push(span.0);
            for lane in self.lanes.clone() {
                let (fold, numbers) = match row < next {
                    true => (self.fold(row..next, lane), self.numbers()),
                    false => (Fold::NONE, None),
                };
                let first = |last| {
                    let found = numbers.and_then(|numbers| numbers.first(lane, row..next, last));
                    found.and_then(|found| self.found(found, lane))
                };
                m4.first.push(first(false));
                m4.min.push(self.found(fold.min, lane));
                m4.max.push(self.found(fold.max, lane));
                m4.last.push(first(true));
                m4.count.push(fold.count as u64);
                m4.gaps.push(fold.gaps as u64);
            }
            row = next;
        }
        Some(m4)
    }

    /// Hands the numbers of `[start, stop]` to `visit`, see [`Numbers::scan`]; false
    /// for a whole array, texts and nulls.
    pub(crate) fn scan(
        &self,
        (start, stop): (u64, u64),
        visit: &mut dyn FnMut(&[u64], &[f64]),
    ) -> bool {
        let Some(numbers) = self.numbers().filter(|_| !self.array) else {
            return false;
        };
        let rows = self.times.lower_bound(start)..self.times.upper_bound(stop);
        numbers.scan(self.times, self.lanes.start, rows, visit);
        true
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

    fn numbers(&self) -> Option<&'a Numbers> {
        match self.values {
            Values::Numbers(numbers) => Some(numbers),
            Values::Nulls | Values::Strings(_) => None,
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

    /// The sample of a value found in `lane`, `(value, row)`, e.g. the lowest of a
    /// fold, without reading the value again; `None` unless it is finite.
    fn found(&self, (value, row): (f64, usize), lane: usize) -> Option<(u64, Number)> {
        let numbers = self.numbers().filter(|_| value.is_finite())?;
        Some((self.times[row], numbers.number(value, row, lane)))
    }

    /// The sample at `time` as `pick` says, `None` without one.
    pub(crate) fn at(&self, time: u64, pick: Pick) -> Option<Sample> {
        let row = match pick {
            Pick::AtOrBefore => self.times.upper_bound(time).checked_sub(1),
            Pick::AtOrAfter => {
                Some(self.times.lower_bound(time)).filter(|&row| row < self.times.len())
            }
            Pick::Nearest => self.times.closest(time),
        }?;
        Some(self.sample(row))
    }

    /// The runs of equal values in `[start, stop]`, the first `limit`. Neighbouring runs
    /// narrower than `min_width` merge into one without a value; a single narrow one
    /// keeps its value, so that short pulses stay visible.
    pub(crate) fn runs(&self, (start, stop): (u64, u64), min_width: u64, limit: usize) -> Runs {
        let (mut row, end) = (self.times.lower_bound(start), self.times.upper_bound(stop));
        if row > 0 && row < end {
            // a value from before the range that changes at its first time was listed there
            let same_time = row..self.times.upper_bound(self.times[row]);
            let (rows_end, next) = (same_time.end, self.change(row - 1, same_time));
            if next < rows_end {
                row = next;
            }
        }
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
                    // a time goes whole to the next answer, unless it fills this one
                    more_from = match runs.partition_point(|run| run.start < time) {
                        0 => Some(time.saturating_add(1)),
                        earlier => {
                            runs.truncate(earlier);
                            Some(time)
                        }
                    };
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
    /// end.
    fn change(&self, row: usize, mut rows: Range<usize>) -> usize {
        let end = rows.end;
        match self.values {
            Values::Nulls => end,
            // row by row, as one element may change long before another
            Values::Numbers(numbers) if self.array => rows
                .find(|&next| {
                    (self.lanes.clone())
                        .any(|lane| numbers.get(row, lane) != numbers.get(next, lane))
                })
                .unwrap_or(end),
            Values::Numbers(numbers) => numbers.change(self.lanes.start, row, rows),
            Values::Strings(strings) => strings.change(row, rows),
        }
    }

    /// Whether `row` is null in all lanes.
    fn is_null(&self, row: usize) -> bool {
        match self.values {
            Values::Strings(strings) => strings.get(row).is_none(),
            _ => (self.lanes.clone()).all(|lane| self.number(row, lane) == Some(Number::Null)),
        }
    }

    /// The samples of `[start, stop]`, the first `limit`, and where to go on from.
    pub(crate) fn raw(&self, (start, stop): (u64, u64), limit: usize) -> Rows {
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

    /// The start of the `index`th bucket.
    fn start(&self, index: u128) -> u64 {
        let cut = index * self.width / self.parts;
        (u128::from(self.a) + cut.saturating_sub(self.lead)) as u64
    }
}

#[cfg(test)]
pub(crate) mod tests;
