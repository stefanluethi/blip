//! The values received, as tables: each path that values are sent to is a table with
//! a column per leaf of its values, e.g. the fields of a record, sharing the
//! timestamps of the table. A column is a trace.

use super::flatten::{Flat, Leaf};
use super::growing::{Count, Growing, share};
use super::numbers::{DisplayFormat, Extent, Labels, Number, NumberKind, Numbers};
use super::sorted::{self, lower_bound, upper_bound};
use super::time_base::seconds_since;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

/// A value older than this many values of its path is dropped: putting it in its place
/// moves all newer ones, which takes about 1 ms for this many, but a minute for a
/// stream of values from a clock minutes behind, e.g. of a second outpost.
const MAX_LATE: usize = 1 << 16;

/// The value of a string trace that is null.
const NULL_TEXT: u32 = u32::MAX;

/// The samples of a trace declared by metadata that has none yet: its kind is not known.
static DECLARED: Samples = Samples::Empty(0);

/// What a text held in a [`Strings`] costs beside its bytes: the slots of `texts` and
/// `known`, counted as a model as the allocator does not tell.
const TEXT_OVERHEAD: u64 = 96;

/// The texts of a string trace, each different text kept once.
#[derive(Debug, Default, PartialEq)]
pub struct Strings {
    /// The index of the text of each sample in `texts`, [`NULL_TEXT`] for null.
    ids: Growing<u32>,
    /// The text of an id, held twice with `known`; empty for an id in `free`.
    texts: Vec<Box<str>>,
    known: HashMap<Box<str>, u32>,
    /// How many samples have the text of each id.
    counts: Vec<u32>,
    /// The ids of texts no sample has, for the next new text.
    free: Vec<u32>,
    /// What the texts held cost, see [`Self::text_bytes`].
    bytes: u64,
}

impl Strings {
    fn with_nulls(count: usize) -> Self {
        Self {
            ids: vec![NULL_TEXT; count].into(),
            ..Self::default()
        }
    }

    fn push(&mut self, text: Option<&str>) {
        let id = match text {
            None => NULL_TEXT,
            Some(text) => match self.known.get(text) {
                Some(&id) => {
                    self.counts[id as usize] += 1;
                    id
                }
                None => {
                    let id = match self.free.pop() {
                        Some(id) => {
                            self.texts[id as usize] = text.into();
                            self.counts[id as usize] = 1;
                            id
                        }
                        None => {
                            self.texts.push(text.into());
                            self.counts.push(1);
                            self.texts.len() as u32 - 1
                        }
                    };
                    self.known.insert(text.into(), id);
                    self.bytes += 2 * text.len() as u64 + TEXT_OVERHEAD;
                    id
                }
            },
        };
        self.ids.push(id);
    }

    /// Drops the first `rows` samples, and the texts that no sample has then.
    fn drop_front(&mut self, rows: usize) {
        for &id in &self.ids[..rows] {
            if id == NULL_TEXT {
                continue;
            }
            let count = &mut self.counts[id as usize];
            *count -= 1;
            if *count == 0 {
                let text = std::mem::take(&mut self.texts[id as usize]);
                self.known.remove(&*text);
                self.free.push(id);
                self.bytes -= 2 * text.len() as u64 + TEXT_OVERHEAD;
            }
        }
        self.ids.drop_front(rows);
    }

    /// What the texts held cost: twice their bytes, as `known` has them too, and a
    /// fixed amount for each.
    fn text_bytes(&self) -> u64 {
        self.bytes
    }

    /// How many texts are held.
    #[cfg(test)]
    pub(crate) fn held(&self) -> usize {
        self.known.len()
    }

    /// The text of the `index`th sample, `None` for null.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.texts.get(self.ids[index] as usize).map(|text| &**text)
    }

    /// Whether the `a`th and the `b`th sample are the same text or both null.
    pub fn same(&self, a: usize, b: usize) -> bool {
        self.ids[a] == self.ids[b]
    }
}

/// The samples of a trace.
#[derive(Debug, PartialEq)]
pub enum Samples {
    /// This many nulls so far, so the kind is not known yet.
    Empty(usize),
    /// Numbers or bools.
    Numbers(Numbers),
    Strings(Strings),
    /// Arrays of numbers or bools with the same `shape` in every sample, the elements
    /// of a sample in a row of `elements`. Their kind is unknown while all elements
    /// were null.
    Arrays {
        shape: Vec<usize>,
        elements: Numbers,
    },
}

/// The kind of `leaf` as named in warnings.
fn leaf_kind(leaf: &Leaf) -> &'static str {
    match leaf {
        Leaf::Null => "null",
        Leaf::Number(number) => number.kind_name(),
        Leaf::Text(_) => "string",
        Leaf::Array { .. } => "array",
        Leaf::Invalid(_) => "invalid value",
    }
}

impl Samples {
    /// The number of samples.
    pub fn len(&self) -> usize {
        match self {
            Self::Empty(count) => *count,
            Self::Numbers(numbers) => numbers.rows(),
            Self::Strings(strings) => strings.ids.len(),
            Self::Arrays { elements, .. } => elements.rows(),
        }
    }

    /// Whether there is no sample.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn push_null(&mut self) {
        match self {
            Self::Empty(count) => *count += 1,
            Self::Numbers(numbers) => numbers.push_nulls(1),
            Self::Strings(strings) => strings.push(None),
            Self::Arrays { elements, .. } => elements.push_nulls(1),
        }
    }

    /// What decides what views can show of the samples: their variant and the kind
    /// of their numbers.
    fn kind(&self) -> (u8, Option<NumberKind>) {
        match self {
            Self::Empty(_) => (0, None),
            Self::Numbers(numbers) => (1, numbers.kind()),
            Self::Strings(_) => (2, None),
            Self::Arrays { elements, .. } => (3, elements.kind()),
        }
    }

    /// Appends `leaf` of `flat` whose texts are in `texts`, unless its kind does not match.
    fn push(&mut self, leaf: &Leaf, flat: &Flat, texts: &str) -> Result<(), String> {
        if let (Self::Empty(count), leaf) = (&*self, leaf) {
            let count = *count;
            *self = match leaf {
                Leaf::Null => Self::Empty(count),
                Leaf::Number(_) => Self::Numbers(Numbers::default()),
                Leaf::Text(_) => Self::Strings(Strings::default()),
                Leaf::Array { shape, .. } => {
                    let shape = flat.shapes[shape.clone()].to_vec();
                    Self::Arrays {
                        elements: Numbers::new(shape.iter().product()),
                        shape,
                    }
                }
                Leaf::Invalid(problem) => return Err(problem.clone()),
            };
            match self {
                Self::Empty(_) => {}
                Self::Numbers(numbers)
                | Self::Arrays {
                    elements: numbers, ..
                } => {
                    numbers.push_nulls(count);
                }
                Self::Strings(strings) => *strings = Strings::with_nulls(count),
            }
        }
        match (self, leaf) {
            (samples, Leaf::Null) => samples.push_null(),
            (Self::Numbers(numbers), Leaf::Number(number)) => numbers.push_row(&[*number])?,
            (Self::Strings(strings), Leaf::Text(text)) => {
                strings.push(Some(&texts[text.clone()]));
            }
            (
                Self::Arrays { shape, elements },
                Leaf::Array {
                    shape: got,
                    elements: values,
                },
            ) => {
                let got = &flat.shapes[got.clone()];
                if got != shape.as_slice() {
                    return Err(format!("expected an array of shape {shape:?}, got {got:?}"));
                }
                elements.push_row(&flat.numbers[values.clone()])?;
            }
            (_, Leaf::Invalid(problem)) => return Err(problem.clone()),
            (samples, leaf) => {
                return Err(format!(
                    "expected {}, got {}",
                    samples.type_label(),
                    leaf_kind(leaf)
                ));
            }
        }
        Ok(())
    }

    /// Drops the first `rows` samples.
    fn drop_front(&mut self, rows: usize) {
        match self {
            Self::Empty(count) => *count -= rows,
            Self::Numbers(numbers)
            | Self::Arrays {
                elements: numbers, ..
            } => numbers.drop_front(rows),
            Self::Strings(strings) => strings.drop_front(rows),
        }
    }

    /// Moves the samples to buffers just large enough for them.
    fn compact(&mut self) {
        match self {
            Self::Empty(_) => {}
            Self::Numbers(numbers)
            | Self::Arrays {
                elements: numbers, ..
            } => numbers.compact(),
            Self::Strings(strings) => strings.ids.compact(),
        }
    }

    /// What the samples count with `dropped_rows` more samples dropped, the texts in
    /// proportion to the samples left.
    fn count(&self, dropped_rows: usize) -> Count {
        match self {
            Self::Empty(_) => Count::NONE,
            Self::Numbers(numbers)
            | Self::Arrays {
                elements: numbers, ..
            } => numbers.count(dropped_rows),
            Self::Strings(strings) => {
                let len = strings.ids.len();
                let texts = share(strings.bytes, len.saturating_sub(dropped_rows), len);
                let count = strings.ids.count(1, dropped_rows);
                count.plus(Count {
                    heap: texts,
                    committed: texts,
                    next: texts,
                    compacted: texts,
                    ..Count::NONE
                })
            }
        }
    }

    /// What the texts of a string trace cost, see [`Strings::text_bytes`].
    fn text_bytes(&self) -> u64 {
        match self {
            Self::Strings(strings) => strings.text_bytes(),
            _ => 0,
        }
    }

    /// Moves the last sample to `index`, after the samples before it.
    fn move_last_to(&mut self, index: usize) {
        match self {
            Self::Empty(_) => {}
            Self::Numbers(numbers)
            | Self::Arrays {
                elements: numbers, ..
            } => {
                numbers.move_last_row_to(index);
            }
            Self::Strings(strings) => strings.ids.rotate_tail(index, 1),
        }
    }

    /// The elements of the `index`th sample of an array trace, in row-major order.
    pub fn array_sample(&self, index: usize) -> Option<Elements<'_>> {
        let Self::Arrays { shape, elements } = self else {
            return None;
        };
        let len = shape.iter().product::<usize>();
        ((index + 1) * len <= elements.len()).then_some(Elements {
            numbers: elements,
            start: index * len,
            len,
        })
    }

    /// The `index`th sample written as text, arrays with at most `max_len` elements per
    /// dimension and a line per row as in `format_array`, and numbers in `format`,
    /// floats with at most `digits` significant digits or all of them if `digits` is
    /// `None`. With Labels, numbers with a label in `labels` are written as it.
    pub fn format(
        &self,
        index: usize,
        max_len: usize,
        digits: Option<usize>,
        format: DisplayFormat,
        labels: Option<&Labels>,
    ) -> String {
        match self {
            Self::Empty(_) => "null".to_owned(),
            Self::Numbers(numbers) => numbers.get(index).format_labelled(digits, format, labels),
            Self::Strings(strings) => strings.get(index).unwrap_or("null").to_owned(),
            Self::Arrays { shape, .. } => {
                let elements: Vec<Number> = self
                    .array_sample(index)
                    .map(|elements| elements.iter().collect())
                    .unwrap_or_default();
                format_array(shape, &elements, max_len, &|number: Number| {
                    number.format_labelled(digits, format, labels)
                })
            }
        }
    }

    /// Whether the `index`th sample is null; an array is not, whatever its elements.
    pub fn is_null(&self, index: usize) -> bool {
        match self {
            Self::Empty(_) => true,
            Self::Numbers(numbers) => numbers.get(index).is_null(),
            Self::Strings(strings) => strings.get(index).is_none(),
            Self::Arrays { .. } => false,
        }
    }

    /// The type of the samples, e.g. `float` or `int[2×3]`.
    pub fn type_label(&self) -> String {
        match self {
            Self::Empty(_) => "null".to_owned(),
            Self::Numbers(numbers) => numbers.kind().map_or("null", NumberKind::name).to_owned(),
            Self::Strings(_) => "string".to_owned(),
            Self::Arrays { shape, elements } => {
                let dimensions: Vec<String> = shape.iter().map(usize::to_string).collect();
                format!(
                    "{}[{}]",
                    elements.kind().map_or("null", NumberKind::name),
                    dimensions.join("×")
                )
            }
        }
    }
}

/// The elements of one sample of an array trace.
#[derive(Clone, Copy)]
pub struct Elements<'a> {
    numbers: &'a Numbers,
    start: usize,
    len: usize,
}

impl<'a> Elements<'a> {
    pub fn get(&self, index: usize) -> Option<Number> {
        (index < self.len).then(|| self.numbers.get(self.start + index))
    }

    pub fn iter(&self) -> impl Iterator<Item = Number> + 'a {
        let numbers = self.numbers;
        (self.start..self.start + self.len).map(|index| numbers.get(index))
    }
}

/// A trace as views see it: its samples with the timestamps of its table.
#[derive(Clone, Copy)]
pub struct Trace<'a> {
    pub path: &'a str,
    /// Ascending: a sample older than the newest, e.g. of another outpost sending the
    /// same path, is put in its place, after those with the same timestamp.
    pub timestamps: &'a [u64],
    pub samples: &'a Samples,
    /// For a field of a record, the index of the `.` in `path` before the first field
    /// name, e.g. 3 for `imu.acc.z`.
    pub fields_start: Option<usize>,
}

impl<'a> Trace<'a> {
    /// The lowest and highest finite value of all samples, of all elements of an array
    /// trace, `None` if there is none.
    pub fn value_range(&self) -> Option<(f64, f64)> {
        match self.samples {
            Samples::Numbers(numbers)
            | Samples::Arrays {
                elements: numbers, ..
            } => numbers.total_range(),
            _ => None,
        }
    }

    /// The index of the newest sample at or before `t` (ns), the one current at `t`.
    pub fn index_at(&self, t: u64) -> Option<usize> {
        sorted::index_at(self.timestamps, t)
    }

    /// The index of the sample closest to `t` (ns).
    pub fn closest_index(&self, t: u64) -> Option<usize> {
        sorted::closest_index(self.timestamps, t)
    }

    /// The indices of the samples within `[start, end]` (ns).
    pub fn within(&self, range: (u64, u64)) -> Range<usize> {
        sorted::within(self.timestamps, range)
    }

    /// Whether the trace was declared by metadata and has no samples yet.
    pub(crate) fn is_declared(&self) -> bool {
        matches!(self.samples, Samples::Empty(0))
    }

    /// The numbers of a numeric trace.
    fn series(self) -> Option<Series<'a>> {
        let Samples::Numbers(numbers) = self.samples else {
            return None;
        };
        Some(Series::new(self.timestamps, numbers, 0))
    }
}

#[cfg(test)]
impl Trace<'static> {
    /// A trace without timestamps, kept for the rest of a test.
    pub fn leaked(path: &str, fields_start: Option<usize>, samples: Samples) -> Self {
        Self {
            path: Box::leak(path.into()),
            timestamps: &[],
            samples: Box::leak(Box::new(samples)),
            fields_start,
        }
    }
}

/// The numbers of a numeric trace or of one element of an array trace.
#[derive(Clone, Copy)]
pub struct Series<'a> {
    pub timestamps: &'a [u64],
    numbers: &'a Numbers,
    /// The element of the rows of `numbers`.
    lane: usize,
    /// The row of the first sample.
    first: usize,
    pub kind: NumberKind,
    /// The lowest and highest finite value of all samples, also of those outside a
    /// [`Series::slice`], `None` if there is none.
    pub range: Option<(f64, f64)>,
}

impl<'a> Series<'a> {
    fn new(timestamps: &'a [u64], numbers: &'a Numbers, lane: usize) -> Self {
        Self {
            timestamps,
            numbers,
            lane,
            first: 0,
            kind: numbers.kind().unwrap_or(NumberKind::Float),
            range: numbers.range(lane),
        }
    }

    pub fn len(&self) -> usize {
        self.timestamps.len()
    }

    /// Whether there is no sample.
    pub fn is_empty(&self) -> bool {
        self.timestamps.is_empty()
    }

    /// The value of the `index`th sample as a float for plotting, NaN for null.
    pub fn value(&self, index: usize) -> f64 {
        self.numbers
            .value((self.first + index) * self.numbers.lanes() + self.lane)
    }

    /// The value of the `index`th sample.
    pub fn number(&self, index: usize) -> Number {
        self.numbers
            .get((self.first + index) * self.numbers.lanes() + self.lane)
    }

    /// The lowest and highest finite value of the samples in `range`, and whether one
    /// of them is a gap, read from blocks of samples where it can.
    pub fn extent(&self, range: Range<usize>) -> Extent {
        self.numbers
            .extent(self.lane, self.first + range.start..self.first + range.end)
    }

    /// The index of the newest sample at or before `t` (ns), the one current at `t`.
    pub fn index_at(&self, t: u64) -> Option<usize> {
        sorted::index_at(self.timestamps, t)
    }

    /// The index of the sample closest to `t` (ns).
    pub fn closest_index(&self, t: u64) -> Option<usize> {
        sorted::closest_index(self.timestamps, t)
    }

    /// The indices of the samples within `[start, end]` (ns).
    pub fn within(&self, range: (u64, u64)) -> Range<usize> {
        sorted::within(self.timestamps, range)
    }

    /// The samples within `range`.
    pub fn slice(&self, range: Range<usize>) -> Self {
        Self {
            timestamps: &self.timestamps[range.clone()],
            first: self.first + range.start,
            ..*self
        }
    }

    /// Reduces the series to about two points per one of `buckets` buckets of equally many
    /// samples, the lowest and the highest, so peaks stay visible, and a point with a NaN y
    /// before them for a gap. The extremes come from the blocks of the series, so the cost
    /// follows the buckets and not the samples. The x coordinates are the sample times in
    /// seconds since `origin` in nanoseconds. A series of few samples per bucket is kept
    /// as it is.
    pub fn thin(&self, origin: u64, buckets: usize) -> Vec<[f64; 2]> {
        let x = |index: usize| seconds_since(origin, self.timestamps[index]);
        let len = self.len();
        let buckets = buckets.max(1);
        if len <= buckets * 4 {
            return (0..len)
                .map(|index| [x(index), self.value(index)])
                .collect();
        }
        let mut points: Vec<[f64; 2]> = Vec::with_capacity(buckets * 3);
        for bucket in 0..buckets {
            let (start, end) = (len * bucket / buckets, len * (bucket + 1) / buckets);
            let extent = self.extent(start..end);
            if extent.gap {
                points.push([x(start), f64::NAN]);
            }
            if extent.has_values() {
                // the extreme nearer to the point before first, so the line does not zigzag
                let (first, second) = match points.last() {
                    Some(&[_, y]) if (y - extent.max).abs() < (y - extent.min).abs() => {
                        (extent.max, extent.min)
                    }
                    _ => (extent.min, extent.max),
                };
                points.push([x(start), first]);
                points.push([x(end - 1), second]);
            }
        }
        points
    }
}

/// A column of a table: the samples of a trace.
struct Column {
    path: Box<str>,
    fields_start: Option<usize>,
    table: usize,
    samples: Samples,
    warned: bool,
    /// Whether the column was removed, as it only held nulls of what turned out to be a
    /// record.
    removed: bool,
}

/// The values sent to one path, a column per leaf.
struct Table {
    path: Box<str>,
    timestamps: Growing<u64>,
    columns: Vec<usize>,
    /// How many rows can be appended before a buffer of the table reaches a fill point,
    /// see [`Count::rows`]: at 0 the next value waits for the store to check its memory.
    until_fill: usize,
    /// Whether a value was dropped as it did not fit the columns.
    warned: bool,
    /// Whether a value was dropped as it was too late, warned apart from the rest, as a
    /// clock behind the others is a problem of its own.
    warned_late: bool,
}

impl Table {
    fn warn(&mut self, problem: &str) {
        if !self.warned {
            self.warned = true;
            log::warn!(
                "{}: dropped a value, {problem} (further ones are dropped silently)",
                self.path
            );
        }
    }
}

#[derive(Default)]
pub struct Traces {
    columns: Vec<Column>,
    tables: Vec<Table>,
    by_path: HashMap<Box<str>, usize>,
    tables_by_path: HashMap<Box<str>, usize>,
    /// The columns that were not removed, by their paths, so the fields of a record
    /// follow each other.
    sorted: Vec<usize>,
    /// What the targets say about the traces by their paths, as received, also for
    /// traces without samples yet.
    metadata: BTreeMap<String, proto::TraceMetadata>,
    /// Timestamps of the first and the newest value.
    span: Option<(u64, u64)>,
    /// Changes when a trace is added or removed.
    generation: u64,
    /// Changes when the kind of a trace changes, see [`Self::kinds`].
    kinds: u64,
    /// What the texts of all string traces cost, see [`Strings::text_bytes`].
    text_bytes: u64,
}

/// Whether [`Traces::insert`] took a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub(crate) enum Inserted {
    Done,
    /// A buffer of the table is at a fill point: the value waits until the store has
    /// checked its memory and counted the traces anew.
    Full,
}

impl Traces {
    fn trace(&self, id: usize) -> Trace<'_> {
        let column = &self.columns[id];
        Trace {
            path: &column.path,
            timestamps: &self.tables[column.table].timestamps[..],
            samples: &column.samples,
            fields_start: column.fields_start,
        }
    }

    /// The traces, sorted by path, also those declared by metadata that have no samples
    /// yet, as [`Samples::Empty`] of none without timestamps.
    pub fn iter(&self) -> impl Iterator<Item = Trace<'_>> {
        let mut received = self.sorted.iter().map(|&id| self.trace(id)).peekable();
        let mut declared = self.declared().map(declared_trace).peekable();
        std::iter::from_fn(move || match (received.peek(), declared.peek()) {
            (Some(trace), Some(other)) if other.path < trace.path => declared.next(),
            (Some(_), _) => received.next(),
            (None, _) => declared.next(),
        })
    }

    /// The paths of the traces declared by metadata without samples, sorted.
    fn declared(&self) -> impl Iterator<Item = &str> {
        (self.metadata.keys())
            .map(String::as_str)
            .filter(|path| self.declares(path))
    }

    /// Whether the metadata at `path` declares a trace without samples: not one that
    /// has samples, nor a record or an element of an array, which are no traces.
    fn declares(&self, path: &str) -> bool {
        if self.by_path.contains_key(path)
            || self.tables_by_path.contains_key(path)
            || parse_element_path(path).is_some()
        {
            return false;
        }
        // before data a record is known by the metadata of its fields
        let fields = format!("{path}.");
        let has_declared_field = (self.metadata.range::<String, _>(&fields..).next())
            .is_some_and(|(other, _)| other.starts_with(&fields));
        !has_declared_field && self.field_paths(path).next().is_none()
    }

    /// The paths values were sent to with the timestamps of their values, e.g. a
    /// record once.
    pub fn tables(&self) -> impl Iterator<Item = (&str, &[u64])> {
        self.tables
            .iter()
            .map(|table| (&*table.path, &table.timestamps[..]))
    }

    /// Changes whenever a trace is added or removed.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Changes whenever the kind of a trace changes, e.g. with its first value or the
    /// first float of an integer trace, which changes what views can show of it.
    pub fn kinds(&self) -> u64 {
        self.kinds
    }

    /// Appends `leaf` to the samples of the column `id`, counting a change of their
    /// kind.
    fn push_leaf(
        &mut self,
        id: usize,
        leaf: &Leaf,
        flat: &Flat,
        texts: &str,
    ) -> Result<(), String> {
        let column = &mut self.columns[id];
        let kind = column.samples.kind();
        let text_bytes = column.samples.text_bytes();
        let pushed = column.samples.push(leaf, flat, texts);
        self.text_bytes += column.samples.text_bytes() - text_bytes;
        if column.samples.kind() != kind {
            self.kinds += 1;
            // the numbers of a column that changes kind are copied
            self.tables[column.table].until_fill = 0;
        }
        pushed
    }

    /// Removes the traces and their samples, keeping the metadata.
    pub fn clear_samples(&mut self) {
        let metadata = std::mem::take(&mut self.metadata);
        *self = Self::default();
        self.metadata = metadata;
    }

    /// Keeps the metadata of the trace at its path, replacing the older: an expected
    /// range that is not finite or not ascending is dropped, metadata with only a path
    /// removes the entry. Returns whether a path got or lost its metadata, which may
    /// declare a trace or remove one, see [`Self::iter`].
    pub fn set_metadata(&mut self, metadata: &proto::TraceMetadata) -> bool {
        let mut metadata = metadata.clone();
        if let Some(range) = &metadata.range
            && !(range.min.is_finite() && range.max.is_finite() && range.min < range.max)
        {
            log::warn!(
                "Ignoring the expected range of {}: it is not finite or not ascending",
                metadata.path
            );
            metadata.range = None;
        }
        if metadata.unit.is_empty()
            && metadata.description.is_empty()
            && metadata.labels.is_empty()
            && metadata.range.is_none()
        {
            self.metadata.remove(&metadata.path).is_some()
        } else {
            (self.metadata)
                .insert(metadata.path.clone(), metadata)
                .is_none()
        }
    }

    /// The metadata of the trace at `path`, or of the array trace of an element written
    /// by [`element_path`].
    pub fn metadata(&self, path: &str) -> Option<&proto::TraceMetadata> {
        match self.metadata.get(path) {
            Some(metadata) => Some(metadata),
            None => self.metadata.get(parse_element_path(path)?.0),
        }
    }

    /// The unit of the trace at `path`, if it has one.
    pub fn unit(&self, path: &str) -> Option<&str> {
        self.metadata(path)
            .map(|metadata| metadata.unit.as_str())
            .filter(|unit| !unit.is_empty())
    }

    /// The description of the trace at `path`, if it has one.
    pub fn description(&self, path: &str) -> Option<&str> {
        self.metadata(path)
            .map(|metadata| metadata.description.as_str())
            .filter(|description| !description.is_empty())
    }

    /// The labels of the values of the trace at `path`, if it has some.
    pub fn labels(&self, path: &str) -> Option<&Labels> {
        self.metadata(path)
            .map(|metadata| &metadata.labels)
            .filter(|labels| !labels.is_empty())
    }

    /// The range the trace at `path` is expected to stay in.
    pub fn expected(&self, path: &str) -> Option<(f64, f64)> {
        let range = self.metadata(path)?.range.as_ref()?;
        Some((range.min, range.max))
    }

    /// The trace at `path`, also one declared by metadata without samples, see
    /// [`Self::iter`].
    pub fn get(&self, path: &str) -> Option<Trace<'_>> {
        match self.by_path.get(path) {
            Some(&id) => Some(self.trace(id)),
            None => (self.metadata.get_key_value(path))
                .filter(|_| self.declares(path))
                .map(|(path, _)| declared_trace(path)),
        }
    }

    /// The numbers shown for `path`: a numeric trace, or an element of an array
    /// trace written by [`element_path`].
    pub fn series(&self, path: &str) -> Option<Series<'_>> {
        if let Some(trace) = self.get(path) {
            return trace.series();
        }
        let (path, indices) = parse_element_path(path)?;
        let trace = self.get(path)?;
        let Samples::Arrays { shape, elements } = trace.samples else {
            return None;
        };
        if indices.len() != shape.len()
            || indices.iter().zip(shape).any(|(index, len)| index >= len)
        {
            return None;
        }
        let lane = indices
            .iter()
            .zip(shape)
            .fold(0, |offset, (index, len)| offset * len + index);
        Some(Series::new(trace.timestamps, elements, lane))
    }

    /// The paths of the fields of the record at `path`, also of nested records, but not
    /// of traces whose names only contain a `.`, e.g. `v1.2`.
    pub fn field_paths<'a>(&'a self, path: &str) -> impl Iterator<Item = &'a str> + use<'a> {
        let prefix = format!("{path}.");
        let path_len = path.len();
        let start = self
            .sorted
            .partition_point(|&id| *self.columns[id].path < *prefix);
        self.sorted[start..]
            .iter()
            .map(|&id| &self.columns[id])
            .take_while(move |column| column.path.starts_with(&prefix))
            .filter(move |column| column.fields_start.is_some_and(|start| start <= path_len))
            .map(|column| &*column.path)
    }

    /// Timestamps of the first and the newest value of all traces.
    pub fn time_span(&self) -> Option<(u64, u64)> {
        self.span
    }

    /// Whether a sample at `path` was dropped as its kind did not match, for tests.
    #[cfg(test)]
    pub fn warned(&self, path: &str) -> bool {
        let column = &self.columns[self.by_path[path]];
        let table = &self.tables[column.table];
        column.warned || table.warned || table.warned_late
    }

    /// Appends `value` as if received, for tests.
    #[cfg(any(test, feature = "test-util"))]
    pub fn append(&mut self, value: &proto::Sample) {
        let tape = super::value::Value::from(&value.value);
        let mut flat = Flat::default();
        flat.fill(tape.as_ref());
        while self.insert(&value.path, value.timestamp, &flat, tape.texts()) == Inserted::Full {
            self.recount();
        }
    }

    /// Drops the samples older than `t`, from all traces, and the texts they held.
    pub(crate) fn drop_before(&mut self, t: u64) {
        for table in &mut self.tables {
            let rows = lower_bound(&table.timestamps, t);
            table.timestamps.drop_front(rows);
            for &id in &table.columns {
                let samples = &mut self.columns[id].samples;
                let text_bytes = samples.text_bytes();
                samples.drop_front(rows);
                self.text_bytes -= text_bytes - samples.text_bytes();
            }
        }
        self.span = (self.tables.iter())
            .filter_map(|table| Some((*table.timestamps.first()?, *table.timestamps.last()?)))
            .reduce(|(first, last), (other_first, other_last)| {
                (first.min(other_first), last.max(other_last))
            });
    }

    /// What the buffers of `table` count, with the samples older than `cut` dropped.
    fn table_count(&self, table: &Table, cut: Option<u64>) -> Count {
        let dropped = cut.map_or(0, |t| lower_bound(&table.timestamps, t));
        let timestamps = table.timestamps.count(1, dropped);
        (table.columns.iter()).fold(timestamps, |count, &id| {
            count.plus(self.columns[id].samples.count(dropped))
        })
    }

    /// What the buffers of all traces count, with the samples older than `cut` dropped.
    pub(crate) fn count(&self, cut: Option<u64>) -> Count {
        (self.tables.iter()).fold(Count::NONE, |count, table| {
            count.plus(self.table_count(table, cut))
        })
    }

    /// Counts the buffers of all traces and lets each table take the rows up to its next
    /// fill point.
    pub(crate) fn recount(&mut self) -> Count {
        let mut total = Count::NONE;
        for index in 0..self.tables.len() {
            let count = self.table_count(&self.tables[index], None);
            self.tables[index].until_fill = count.rows.max(1);
            total = total.plus(count);
        }
        total
    }

    /// Moves the samples of all traces to buffers just large enough for them.
    pub(crate) fn compact(&mut self) {
        for table in &mut self.tables {
            table.timestamps.compact();
            for &id in &table.columns {
                self.columns[id].samples.compact();
            }
        }
    }

    /// What the texts of all string traces cost.
    pub(crate) fn text_bytes(&self) -> u64 {
        self.text_bytes
    }

    /// Adds a column for the leaf `field` of `table`, e.g. `.acc`, with nulls for the
    /// values so far, unless a trace of another table has its path.
    fn add_column(&mut self, table: usize, field: &str) -> Option<usize> {
        let path: Box<str> = format!("{}{field}", self.tables[table].path).into();
        if self.by_path.contains_key(&path) {
            return None;
        }
        let id = self.columns.len();
        let at = self
            .sorted
            .partition_point(|&other| self.columns[other].path < path);
        self.sorted.insert(at, id);
        self.by_path.insert(path.clone(), id);
        let table_path_len = self.tables[table].path.len();
        self.columns.push(Column {
            path,
            fields_start: (!field.is_empty()).then_some(table_path_len),
            table,
            samples: Samples::Empty(self.tables[table].timestamps.len()),
            warned: false,
            removed: false,
        });
        self.tables[table].columns.push(id);
        // the nulls of the rows so far are allocated at once
        self.tables[table].until_fill = 0;
        self.generation += 1;
        Some(id)
    }

    /// Removes the column `id`, which only held nulls.
    fn remove_column(&mut self, id: usize) {
        self.columns[id].removed = true;
        self.by_path.remove(&self.columns[id].path);
        self.sorted.retain(|&other| other != id);
        let table = self.columns[id].table;
        self.tables[table].columns.retain(|&other| other != id);
        self.generation += 1;
    }

    /// The column of `table` with the leaf `field`, looked for first at `hint`, the
    /// index among the columns of the table where the fields usually are.
    fn find_column(&self, table: usize, field: &str, hint: usize) -> Option<usize> {
        let table = &self.tables[table];
        let start = table.path.len();
        let is_field = |&id: &usize| self.columns[id].path[start..] == *field;
        match table.columns.get(hint) {
            Some(&id) if is_field(&id) => Some(id),
            _ => table.columns.iter().copied().find(is_field),
        }
    }

    /// Appends the value at `path` with `timestamp`, flattened into `flat`, its texts in
    /// `texts`: a sample to the trace of each of its leaves. The first record at a path
    /// sets its fields: a record with other fields is dropped, a field whose value does
    /// not fit its trace is null. A value that does not fit the trace at `path` is
    /// dropped, as is a value older than `MAX_LATE` values of its path. Takes nothing
    /// while a buffer of the table is at a fill point, see [`Inserted::Full`].
    pub(crate) fn insert(
        &mut self,
        path: &str,
        timestamp: u64,
        flat: &Flat,
        texts: &str,
    ) -> Inserted {
        let table = match self.tables_by_path.get(path) {
            Some(&table) => {
                if self.tables[table].until_fill == 0 {
                    return Inserted::Full;
                }
                let table_ref = &mut self.tables[table];
                let timestamps = &table_ref.timestamps;
                let newer = timestamps.len() - upper_bound(timestamps, timestamp);
                if newer > MAX_LATE {
                    if !table_ref.warned_late {
                        table_ref.warned_late = true;
                        log::warn!(
                            "{}: dropped a value older than the newest {MAX_LATE}, e.g. from \
                             a clock behind the others sending to the path (further ones are \
                             dropped silently)",
                            table_ref.path
                        );
                    }
                    return Inserted::Done;
                }
                table
            }
            // nothing to keep, or another trace has a path of the value
            None if flat.leaves.is_empty() || self.is_taken(path, flat) => return Inserted::Done,
            None => {
                self.tables.push(Table {
                    path: path.into(),
                    timestamps: Growing::default(),
                    columns: vec![],
                    // the first row allocates a few items, which needs no check
                    until_fill: 1,
                    warned: false,
                    warned_late: false,
                });
                self.tables_by_path
                    .insert(path.into(), self.tables.len() - 1);
                self.tables.len() - 1
            }
        };
        let rows = self.tables[table].timestamps.len();
        let kept = if flat.is_record() {
            self.insert_record(table, flat, texts)
        } else {
            self.insert_scalar(table, flat, texts)
        };
        if !kept {
            return Inserted::Done;
        }
        // the traces without a sample, e.g. of a missing record or a field that did not
        // fit
        for &id in &self.tables[table].columns {
            let samples = &mut self.columns[id].samples;
            if samples.len() == rows {
                samples.push_null();
            }
        }

        let table = &mut self.tables[table];
        // searched before the new timestamp is appended, which would leave them unsorted
        let at = upper_bound(&table.timestamps, timestamp);
        table.timestamps.push(timestamp);
        table.until_fill = table.until_fill.saturating_sub(1);
        if at + 1 < table.timestamps.len() {
            table.timestamps.rotate_tail(at, 1);
            for &id in &table.columns {
                self.columns[id].samples.move_last_to(at);
            }
        }
        self.span = Some(self.span.map_or((timestamp, timestamp), |(first, last)| {
            (first.min(timestamp), last.max(timestamp))
        }));
        Inserted::Done
    }

    /// Whether another trace has the path of the value in `flat` at `path`, or of one
    /// of its fields.
    fn is_taken(&self, path: &str, flat: &Flat) -> bool {
        match flat.is_record() {
            true => (flat.leaves.iter()).any(|(field, _)| {
                self.by_path
                    .contains_key(&*format!("{path}{}", flat.field(field)))
            }),
            false => self.by_path.contains_key(path),
        }
    }

    /// Appends the value in `flat`, which is no record, to `table`. Returns whether it
    /// did: a null of a record leaves a gap in all its fields, other values do not fit
    /// a record.
    fn insert_scalar(&mut self, table: usize, flat: &Flat, texts: &str) -> bool {
        let leaf = &flat.leaves[0].1;
        let record = self.tables[table]
            .columns
            .iter()
            .any(|&id| self.columns[id].fields_start.is_some());
        match (record, leaf) {
            (true, Leaf::Null) => true,
            (true, leaf) => {
                let problem = format!("a record cannot become {}", leaf_kind(leaf));
                self.tables[table].warn(&problem);
                false
            }
            (false, leaf) => {
                let Some(id) = self
                    .find_column(table, "", 0)
                    .or_else(|| self.add_column(table, ""))
                else {
                    self.tables[table].warn("a field of a record has the path");
                    return false;
                };
                match self.push_leaf(id, leaf, flat, texts) {
                    Ok(()) => true,
                    Err(problem) => {
                        self.tables[table].warn(&problem);
                        false
                    }
                }
            }
        }
    }

    /// Appends the leaves of the record in `flat` to the traces of their fields in
    /// `table`, which the first record at its path sets. Returns whether it did, i.e.
    /// the record has the fields of the first; a leaf that does not fit its trace is
    /// left for a null.
    fn insert_record(&mut self, table: usize, flat: &Flat, texts: &str) -> bool {
        // a trace that only received nulls so far turns out to be a record
        if let Some(id) = self.find_column(table, "", 0) {
            if !matches!(self.columns[id].samples, Samples::Empty(_)) {
                let kind = self.columns[id].samples.type_label();
                self.tables[table].warn(&format!("a {kind} trace cannot become a record"));
                return false;
            }
            self.remove_column(id);
        }
        let known = &self.tables[table].columns;
        if known.is_empty() {
            // the first record sets the fields, unless another trace has a path of them
            let table_path = self.tables[table].path.clone();
            if self.is_taken(&table_path, flat) {
                self.tables[table].warn("another trace has the path of a field");
                return false;
            }
            for (field, _) in &flat.leaves {
                self.add_column(table, flat.field(field));
            }
        } else {
            let same = flat.leaves.len() == known.len()
                && (flat.leaves.iter().enumerate()).all(|(index, (field, _))| {
                    self.find_column(table, flat.field(field), index).is_some()
                });
            if !same {
                self.tables[table].warn("its fields are not those of the first record at the path");
                return false;
            }
        }
        for (index, (field, leaf)) in flat.leaves.iter().enumerate() {
            let id = (self.find_column(table, flat.field(field), index))
                .expect("the record has the fields of the table");
            if let Err(problem) = self.push_leaf(id, leaf, flat, texts) {
                let column = &mut self.columns[id];
                if !column.warned {
                    column.warned = true;
                    log::warn!(
                        "{}: dropped a sample, {problem} (further ones are dropped silently)",
                        column.path
                    );
                }
            }
        }
        true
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

/// The path of an element of an array trace, e.g. `adc[1][0]`.
pub fn element_path(path: &str, indices: &[usize]) -> String {
    indices
        .iter()
        .fold(path.to_owned(), |path, index| format!("{path}[{index}]"))
}

/// The trace at `path` declared by metadata, without samples.
fn declared_trace(path: &str) -> Trace<'_> {
    Trace {
        path,
        timestamps: &[],
        samples: &DECLARED,
        fields_start: None,
    }
}

/// The trace path and the indices of an element path written by [`element_path`].
pub(crate) fn parse_element_path(path: &str) -> Option<(&str, Vec<usize>)> {
    let segment_start = path.rfind('/').map_or(0, |slash| slash + 1);
    let open = segment_start + path[segment_start..].find('[')?;
    let indices = path[open..].strip_prefix('[')?.strip_suffix(']')?;
    let indices = indices
        .split("][")
        .map(|index| index.parse().ok())
        .collect::<Option<_>>()?;
    Some((&path[..open], indices))
}

#[cfg(test)]
mod tests;
