//! What the reads of a [`Store`](super::Store) answer: owned values, as small as
//! asked for.

use crate::store::numbers::{DisplayFormat, Labels, Number};

/// The buckets of a range as a plot draws them, see [`Store::m4`](super::Store::m4).
/// Each list but `starts` holds `starts.len() × lanes` entries, by bucket and then by
/// lane: the entry of lane `l` in bucket `b` is at `b × lanes + l`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct M4 {
    /// The time each bucket starts at in nanoseconds, the first clipped to the range.
    pub starts: Vec<u64>,
    /// The values per bucket: the elements of an array trace, else 1.
    pub lanes: usize,
    /// The first sample with a finite value, with its own time, `None` without one.
    pub first: Vec<Option<(u64, Number)>>,
    /// The sample with the lowest finite value, the first of equal ones. Integers beyond
    /// 2^53 are compared as floats: of two that share a float the first is taken.
    pub min: Vec<Option<(u64, Number)>>,
    /// The sample with the highest finite value, compared as for `min`.
    pub max: Vec<Option<(u64, Number)>>,
    /// The last sample with a finite value.
    pub last: Vec<Option<(u64, Number)>>,
    /// The samples with a finite value, also the texts that are not null.
    pub count: Vec<u64>,
    /// The samples without a finite value (null, infinite), which a plot shows as a gap.
    pub gaps: Vec<u64>,
}

impl M4 {
    /// The points of a curve through the buckets of one lane, in seconds since
    /// `origin`: the selectors of each bucket by their time, those of one time in the
    /// order first, min, max, last, each sample once. A NaN breaks it where a bucket has
    /// a gap: before its values, after them or among them, as `store` holds the first
    /// and the last sample of the bucket at `path`, the last bucket up to `end`. So a
    /// bucket has six points at most.
    #[cfg(any(feature = "widgets", feature = "mcp"))]
    pub(crate) fn curve(
        &self,
        (store, path): (&dyn super::Store, &str),
        end: u64,
        origin: u64,
    ) -> Vec<[f64; 2]> {
        use super::Pick;
        use crate::store::time_base::seconds_since;
        let gap_at = |time, pick| {
            let sample = store.at(path, time, pick)?;
            let is_gap = !sample.value.number().as_f64().is_finite();
            is_gap.then(|| [seconds_since(origin, sample.time), f64::NAN])
        };
        let mut points: Vec<[f64; 2]> = Vec::with_capacity(self.starts.len() * 5);
        for (bucket, &start) in self.starts.iter().enumerate() {
            let (before, after) = match (self.gaps[bucket], self.count[bucket]) {
                (0, _) => (None, None),
                (_, 0) => (Some([seconds_since(origin, start), f64::NAN]), None),
                _ => {
                    let stop = self.starts.get(bucket + 1).map_or(end, |next| next - 1);
                    let first = gap_at(start, Pick::AtOrAfter);
                    (first, gap_at(stop, Pick::AtOrBefore))
                }
            };
            points.extend(before);
            let first = points.len();
            let mut selected =
                [&self.first, &self.min, &self.max, &self.last].map(|list| list[bucket]);
            // stable, so that the first comes first and the last last among samples of
            // one time, of which only a repeat of the one before is left out
            selected.sort_by_key(|selected| selected.map(|(time, _)| time));
            let mut last = None;
            for selected in selected.into_iter().flatten() {
                if last != Some(selected) {
                    let (time, number) = selected;
                    points.push([seconds_since(origin, time), number.as_f64()]);
                    last = Some(selected);
                }
            }
            // among the values: the lines to the first and from the last stay
            let among = self.gaps[bucket] > 0 && before.is_none() && after.is_none();
            if let Some(&[time, _]) = points.get(first).filter(|_| among) {
                points.insert(first + 1, [time, f64::NAN]);
            }
            points.extend(after);
        }
        points
    }
}

/// The samples of a range counted in [`Bins`](super::Bins).
#[cfg(any(feature = "widgets", feature = "mcp"))]
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Counts {
    /// The samples in each bin.
    pub bins: Vec<u64>,
    /// The samples below and above the range binned, which are not binned.
    pub below: u64,
    pub above: u64,
    /// The mean and the population standard deviation of the binned samples, each
    /// counted once, `None` without one.
    pub mean: Option<f64>,
    pub std_dev: Option<f64>,
}

#[cfg(feature = "widgets")]
impl Counts {
    /// All samples counted, binned or below or above the bins.
    pub(crate) fn total(&self) -> u64 {
        self.bins.iter().sum::<u64>() + self.below + self.above
    }

    /// The share of `count` samples in percent of all samples counted.
    pub(crate) fn share(&self, count: u64) -> f64 {
        100.0 * count as f64 / self.total().max(1) as f64
    }

    /// The share of each bin in percent.
    pub(crate) fn shares(&self) -> Vec<f64> {
        // summed once, as the bins may be thousands
        let total = self.total().max(1) as f64;
        let shares = self.bins.iter().map(|&count| 100.0 * count as f64 / total);
        shares.collect()
    }
}

/// The runs of a range, at most the limit asked for, in the order of their times.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Runs {
    pub runs: Vec<Run>,
    /// The time in nanoseconds to go on from if the limit cut them, where the first run
    /// left out starts. The runs that start at one time are not split between two
    /// answers, unless more than the limit do: then the rest of them is left out.
    pub more_from: Option<u64>,
}

/// A time that the value of a trace stays the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// The time of its first sample in nanoseconds.
    pub start: u64,
    /// The time of the next sample, also after the range; `None` while there is none.
    pub end: Option<u64>,
    /// The value as it is, a null for a run of nulls; `None` for neighbouring runs too
    /// narrow to tell apart, merged into one.
    pub value: Option<Datum>,
}

/// The samples of a range as they are, at most the limit asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    /// The samples in the order of their times.
    pub samples: Vec<Sample>,
    /// The time in nanoseconds to go on from if the range holds more: the next read
    /// from it gives the samples after these, each once. The samples of one time are
    /// not split between two answers, unless more than the limit share it: then the
    /// rest of them is left out.
    pub more_from: Option<u64>,
}

/// A sample of a trace: its time in nanoseconds and its value as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub time: u64,
    pub value: Datum,
}

/// The value of a sample of any kind of trace.
#[derive(Clone, Debug, PartialEq)]
pub enum Datum {
    /// A number or bool, or null, also a null text.
    Number(Number),
    Text(Box<str>),
    /// The elements of an array in row-major order.
    Array(Box<[Number]>),
}

impl Datum {
    /// The number of a number, null of a text or an array.
    pub(crate) fn number(&self) -> Number {
        match self {
            Datum::Number(number) => *number,
            Datum::Text(_) | Datum::Array(_) => Number::Null,
        }
    }

    /// The value written as text: an array of `shape` (that of its trace) with at most
    /// `max_len` elements per dimension and a line per row, numbers in `format`, floats
    /// with at most `digits` significant digits or all if `None`, and with
    /// [`DisplayFormat::Labels`] as their label in `labels` if they have one.
    pub fn format(
        &self,
        shape: &[usize],
        max_len: usize,
        digits: Option<usize>,
        format: DisplayFormat,
        labels: Option<&Labels>,
    ) -> String {
        let number = |number: Number| number.format_labelled(digits, format, labels);
        match self {
            Datum::Number(value) => number(*value),
            Datum::Text(text) => text.to_string(),
            Datum::Array(elements) => format_array(shape, elements, max_len, &number),
        }
    }
}

/// The `elements` of an array of `shape` written with at most `max_len` elements per
/// dimension, each written by `format`. A 1D array is written on one line like
/// `[1, 2]`, a larger one with a line per row and the columns aligned:
///
/// ```text
/// [[ 1, 2],
///  [10, 3]]
/// ```
///
/// with an empty line between the 2D arrays of a 3D one, and so on.
fn format_array<T: Copy>(
    shape: &[usize],
    elements: &[T],
    max_len: usize,
    format: &dyn Fn(T) -> String,
) -> String {
    let columns = shape.last().copied().unwrap_or(1);
    let is_shown = |mut flat_index: usize| {
        shape.iter().rev().all(|&len| {
            let index = flat_index % len;
            flat_index /= len;
            index < max_len
        })
    };
    let texts: Vec<Option<String>> = elements
        .iter()
        .enumerate()
        .map(|(flat_index, &value)| is_shown(flat_index).then(|| format(value)))
        .collect();
    let mut widths = vec![0; columns.min(max_len)];
    if shape.len() > 1 {
        for (flat_index, text) in texts.iter().enumerate() {
            if let (Some(text), Some(width)) = (text, widths.get_mut(flat_index % columns)) {
                *width = (*width).max(text.chars().count());
            }
        }
    }
    format_nested(shape, &texts, max_len, &widths, 0)
}

/// The `texts` of the elements of a nested array of `shape` at `depth` written as in
/// [`format_array`], with the elements padded to the `widths` of their columns.
fn format_nested(
    shape: &[usize],
    texts: &[Option<String>],
    max_len: usize,
    widths: &[usize],
    depth: usize,
) -> String {
    let Some((&len, inner)) = shape.split_first() else {
        return texts.first().cloned().flatten().unwrap_or_default();
    };
    let stride = inner.iter().product::<usize>();
    let mut parts: Vec<String> = texts
        .chunks(stride.max(1))
        .take(len.min(max_len))
        .enumerate()
        .map(|(index, chunk)| {
            let text = format_nested(inner, chunk, max_len, widths, depth + 1);
            match widths.get(index).filter(|_| inner.is_empty()) {
                Some(&width) => format!("{text:>width$}"),
                None => text,
            }
        })
        .collect();
    if len > max_len {
        parts.push("…".to_owned());
    }
    let separator = if inner.is_empty() {
        ", ".to_owned()
    } else {
        // as many line breaks as dimensions inside, so blocks of rows stand apart
        format!(",{}{}", "\n".repeat(inner.len()), " ".repeat(depth + 1))
    };
    format!("[{}]", parts.join(&separator))
}

#[cfg(test)]
mod tests;
