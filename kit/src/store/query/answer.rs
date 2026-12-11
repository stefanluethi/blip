//! What a store answers to a [`Query`](super::Query): owned values, as small as the
//! query asked for.

use crate::store::numbers::{DisplayFormat, Labels, Number};

/// The answer to a [`Query`](super::Query) of any selection, as a store gives it.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// To [`Select::Buckets`](super::Select::Buckets).
    Buckets(Buckets),
    /// To [`Select::At`](super::Select::At).
    Sample(Sample),
    /// To [`Select::Runs`](super::Select::Runs).
    Runs(Runs),
    /// To [`Select::Join`](super::Select::Join): the pairs `[x, y]`.
    Points(Vec<[f64; 2]>),
    /// To [`Select::Find`](super::Select::Find): the time of the first match in
    /// nanoseconds.
    Hit(u64),
    /// To [`Select::Raw`](super::Select::Raw).
    Rows(Rows),
}

/// The buckets of a range, a column per aggregate asked for, in its order.
#[derive(Clone, Debug, PartialEq)]
pub struct Buckets {
    /// The time each bucket starts at in nanoseconds, the first clipped to the range.
    pub starts: Vec<u64>,
    /// The values per bucket: the elements of an array trace, else 1.
    pub lanes: usize,
    /// Of `starts.len() × lanes` values each, by bucket and then by lane: the value of
    /// lane `l` in bucket `b` is at `b × lanes + l`.
    pub columns: Vec<Column>,
}

impl Buckets {
    /// The `i`th column, of an aggregate that gives values (count, gap, mean, RMS,
    /// standard deviation).
    ///
    /// # Panics
    ///
    /// If the `i`th column holds another kind, which [`Query::of`](super::Query::of)
    /// rules out for the aggregate asked for.
    pub fn values(&self, i: usize) -> &[f64] {
        match &self.columns[i] {
            Column::Values(values) => values,
            _ => panic!("column {i} holds no values"),
        }
    }

    /// The `i`th column, of a histogram.
    ///
    /// # Panics
    ///
    /// If the `i`th column holds another kind, which [`Query::of`](super::Query::of)
    /// rules out for the histogram asked for.
    pub fn histograms(&self, i: usize) -> &[Counts] {
        match &self.columns[i] {
            Column::Histograms(histograms) => histograms,
            _ => panic!("column {i} holds no histograms"),
        }
    }

    /// The `i`th column, of the values outside a band.
    ///
    /// # Panics
    ///
    /// If the `i`th column holds another kind, which [`Query::of`](super::Query::of)
    /// rules out for the values outside asked for.
    pub fn lists(&self, i: usize) -> &[Vec<f64>] {
        match &self.columns[i] {
            Column::Lists(lists) => lists,
            _ => panic!("column {i} holds no lists"),
        }
    }

    /// The `i`th column, of cycles.
    ///
    /// # Panics
    ///
    /// If the `i`th column holds another kind, which [`Query::of`](super::Query::of)
    /// rules out for the cycles asked for.
    pub fn cycles(&self, i: usize) -> &[Option<(f64, f64)>] {
        match &self.columns[i] {
            Column::Cycles(cycles) => cycles,
            _ => panic!("column {i} holds no cycles"),
        }
    }

    /// The `i`th column, of a selector (first, last, min, max).
    ///
    /// # Panics
    ///
    /// If the `i`th column holds another kind, which [`Query::of`](super::Query::of)
    /// rules out for the selector asked for.
    pub fn selected(&self, i: usize) -> &[Option<(u64, Number)>] {
        match &self.columns[i] {
            Column::Selected(selected) => selected,
            _ => panic!("column {i} holds no selected samples"),
        }
    }

    /// The points of a curve through the buckets of one lane whose first columns are
    /// [`M4`](super::M4), in seconds since `origin`: the selectors of each bucket by
    /// their time, those of one time in the order of M4, each sample once, after a NaN
    /// at the start of a bucket with a gap.
    #[cfg(any(feature = "widgets", feature = "mcp"))]
    pub(crate) fn curve(&self, origin: u64) -> Vec<[f64; 2]> {
        use crate::store::time_base::seconds_since;
        let mut points = Vec::with_capacity(self.starts.len() * 5);
        for (bucket, (&start, &gaps)) in self.starts.iter().zip(self.values(4)).enumerate() {
            if gaps > 0.0 {
                points.push([seconds_since(origin, start), f64::NAN]);
            }
            let mut selected: [_; 4] = std::array::from_fn(|i| self.selected(i)[bucket]);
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
        }
        points
    }
}

/// A column of [`Buckets`], of the kind its [`Agg`](super::Agg) gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    /// A number per bucket and lane, NaN for none.
    Values(Vec<f64>),
    /// A sample per bucket and lane, with its time in nanoseconds, `None` for none.
    Selected(Vec<Option<(u64, Number)>>),
    /// Values per bucket and lane, see [`Agg::Outside`](super::Agg::Outside), none for an
    /// empty bucket.
    Lists(Vec<Vec<f64>>),
    /// The counts per bucket and lane, of no sample for an empty bucket.
    Histograms(Vec<Counts>),
    /// The cycles per bucket and lane, see [`Agg::Cycles`](super::Agg::Cycles).
    Cycles(Vec<Option<(f64, f64)>>),
}

/// The samples of a bucket counted in the bins of [`Agg::Histogram`](super::Agg::Histogram).
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Counts {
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

impl Counts {
    /// All samples counted, binned or below or above the bins.
    pub fn total(&self) -> u64 {
        self.bins.iter().sum::<u64>() + self.below + self.above
    }

    /// The share of `count` samples in percent of all samples counted.
    pub fn share(&self, count: u64) -> f64 {
        match self.total() {
            0 => 0.0,
            total => 100.0 * count as f64 / total as f64,
        }
    }

    /// The share of each bin in percent.
    pub fn shares(&self) -> Vec<f64> {
        self.bins.iter().map(|&count| self.share(count)).collect()
    }
}

/// The runs of a range, at most the limit of the query, in the order of their times.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Runs {
    pub runs: Vec<Run>,
    /// The time in nanoseconds the first run left out starts at, if the limit cut them.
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

/// The samples of a range as they are, at most the limit of the query.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    /// The samples in the order of their times.
    pub samples: Vec<Sample>,
    /// The time in nanoseconds to go on from if the range holds more: the next query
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
    #[cfg(any(feature = "widgets", feature = "mcp"))]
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
