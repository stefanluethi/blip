//! Columns of numbers or bools that keep integers exact: a column holds `i64`, or `u64`
//! once an integer above `i64::MAX` arrives, and switches to `f64` with the first float.

use super::blocks::{Blocks, Count};
use super::digest::{CHUNK, CHUNK_DELTA, Chunks, DELTA, Digest};
use super::query::aggregate::Sums;
use std::fmt;
use std::ops::Range;

/// The kind of the numbers of a trace or of the elements of an array trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberKind {
    Integer,
    Float,
    Bool,
}

impl NumberKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Integer => "int",
            Self::Float => "float",
            Self::Bool => "bool",
        }
    }
}

/// Floats show at most this many significant digits in tables and tooltips.
pub const SHOWN_DIGITS: usize = 4;

named_enum! {
    /// How the numbers of a trace are written.
    #[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Default, PartialEq, Eq, Debug)]
    pub enum DisplayFormat {
        /// As decimals, bools as `true` and `false`.
        #[default]
        Default => "Default",
        /// Integers and whole floats in hexadecimal, e.g. `0x1f`.
        Hex => "Hex",
        /// Integers and whole floats in binary, e.g. `0b101`.
        Binary => "Binary",
        /// Numbers with an exponent, e.g. `1.5e3`.
        Scientific => "Scientific",
        /// The label the target declares for the number.
        Labels => "Labels",
    }
}

impl DisplayFormat {
    /// The formats offered for numbers of `kind`, hex and binary only for integers,
    /// none for bools, Labels first if `labelled`.
    pub fn of_kind(kind: NumberKind, labelled: bool) -> &'static [DisplayFormat] {
        use DisplayFormat::{Binary, Default, Hex, Labels, Scientific};
        match (kind, labelled) {
            (NumberKind::Integer, true) => &[Labels, Default, Hex, Binary, Scientific],
            (NumberKind::Integer, false) => &[Default, Hex, Binary, Scientific],
            (NumberKind::Float, true) => &[Labels, Default, Scientific],
            (NumberKind::Float, false) => &[Default, Scientific],
            (NumberKind::Bool, _) => &[],
        }
    }
}

/// The labels of the values of a trace by number, as the target declares them.
pub type Labels = std::collections::BTreeMap<i64, String>;

/// One sample value of a numeric trace or one element of an array trace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Number {
    Null,
    Int(i64),
    Uint(u64),
    Float(f64),
    Bool(bool),
}

impl Number {
    pub fn is_null(self) -> bool {
        self == Self::Null
    }

    /// The number as a float for plotting, NaN for null and bools as 0 and 1.
    pub fn as_f64(self) -> f64 {
        match self {
            Self::Null => f64::NAN,
            Self::Int(value) => value as f64,
            Self::Uint(value) => value as f64,
            Self::Float(value) => value,
            Self::Bool(value) => f64::from(u8::from(value)),
        }
    }

    pub fn kind_name(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Int(_) | Self::Uint(_) => "int",
            Self::Float(_) => "float",
            Self::Bool(_) => "bool",
        }
    }

    /// The number written with `decimals` decimals if it is a float, else as
    /// [`Number::format`] writes it by default.
    pub fn format_fixed(self, decimals: usize) -> String {
        match self {
            Self::Float(value) if value.is_finite() => {
                let text = format!("{value:.decimals$}");
                // a small negative value rounded to zero is written as zero, so that
                // noise around zero does not make a sign blink
                match text.strip_prefix('-') {
                    Some(zero) if zero.chars().all(|c| c == '0' || c == '.') => zero.to_owned(),
                    _ => text,
                }
            }
            _ => self.format(None, DisplayFormat::Default),
        }
    }

    /// The label of an integer or a whole float among `labels`; none for bools, nulls,
    /// fractions and integers outside `i64`.
    pub fn label(self, labels: &Labels) -> Option<&str> {
        let key = match self {
            Self::Int(value) => value,
            Self::Uint(value) => i64::try_from(value).ok()?,
            Self::Float(value) if value.fract() == 0.0 && value.abs() < 2f64.powi(63) => {
                value as i64
            }
            _ => return None,
        };
        labels.get(&key).map(String::as_str)
    }

    /// As [`Number::format`], but with Labels the label of the number if it has one.
    pub fn format_labelled(
        self,
        digits: Option<usize>,
        format: DisplayFormat,
        labels: Option<&Labels>,
    ) -> String {
        if format == DisplayFormat::Labels
            && let Some(label) = labels.and_then(|labels| self.label(labels))
        {
            return label.to_owned();
        }
        self.format(digits, format)
    }

    /// The number written in `format`, a float with at most `digits` significant
    /// digits or all of them if `digits` is `None`. The format does not apply to bools
    /// and nulls, and hex and binary not to floats that are not whole numbers.
    pub fn format(self, digits: Option<usize>, format: DisplayFormat) -> String {
        // a whole float in hex or binary is written as the integer it is
        let whole = match self {
            Self::Float(value) if value.fract() == 0.0 && value.abs() < 2f64.powi(63) => {
                Some(Self::Int(value as i64))
            }
            _ => None,
        };
        match (format, whole.unwrap_or(self)) {
            (_, Self::Null) => "null".to_owned(),
            (_, Self::Bool(value)) => value.to_string(),
            (DisplayFormat::Hex, Self::Int(value)) => {
                format!("{}0x{:x}", sign(value), value.unsigned_abs())
            }
            (DisplayFormat::Hex, Self::Uint(value)) => format!("0x{value:x}"),
            (DisplayFormat::Binary, Self::Int(value)) => {
                format!("{}0b{:b}", sign(value), value.unsigned_abs())
            }
            (DisplayFormat::Binary, Self::Uint(value)) => format!("0b{value:b}"),
            (DisplayFormat::Scientific, _) => match self {
                Self::Int(value) => scientific(value, digits),
                Self::Uint(value) => scientific(value, digits),
                Self::Float(value) if value.is_finite() => scientific(value, digits),
                _ => self.format(digits, DisplayFormat::Default),
            },
            _ => match self {
                Self::Float(value) => match digits {
                    Some(digits) => format_significant(value, digits),
                    None => value.to_string(),
                },
                Self::Int(value) => value.to_string(),
                Self::Uint(value) => value.to_string(),
                _ => unreachable!("null and bools are written above"),
            },
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format(None, DisplayFormat::Default))
    }
}

fn sign(value: i64) -> &'static str {
    if value < 0 { "-" } else { "" }
}

/// `value` with an exponent, with `digits` significant digits or all of them.
fn scientific(value: impl fmt::LowerExp, digits: Option<usize>) -> String {
    let text = match digits {
        Some(digits) => format!("{:.*e}", digits.max(1) - 1, value),
        None => format!("{value:e}"),
    };
    match text.split_once('e') {
        Some((mantissa, exponent)) => format!("{}e{exponent}", trim_zeros(mantissa)),
        None => text,
    }
}

/// `value` with at most `digits` significant digits and no trailing zeros, e.g.
/// `0.0123`. Integer digits are kept, large and small values are written with an
/// exponent.
pub fn format_significant(value: f64, digits: usize) -> String {
    if value == 0.0 || !value.is_finite() {
        return value.to_string();
    }
    let digits = digits.max(1);
    let magnitude = value.abs().log10().floor() as i32;
    if magnitude >= digits.max(6) as i32 || magnitude < -4 {
        return scientific(value, Some(digits));
    }
    let decimals = (digits as i32 - 1 - magnitude).max(0) as usize;
    trim_zeros(&format!("{value:.decimals$}")).to_owned()
}

/// The decimals that write the values of `range` with `digits` significant digits of
/// its largest magnitude, so that all of them have the same decimals and keep their
/// place while they change, or `None` for magnitudes written with an exponent.
pub fn fixed_decimals((low, high): (f64, f64), digits: usize) -> Option<usize> {
    let largest = low.abs().max(high.abs());
    if !largest.is_finite() {
        return None;
    }
    let digits = digits.max(1);
    if largest == 0.0 {
        return Some(0);
    }
    let magnitude = largest.log10().floor() as i32;
    if magnitude >= digits.max(6) as i32 || magnitude < -4 {
        return None;
    }
    Some((digits as i32 - 1 - magnitude).max(0) as usize)
}

/// The widest text of a value of `range` written with `decimals` decimals, made of
/// the widest digit, with a sign if the range has negative values, to reserve room
/// for any of them.
pub fn widest_fixed((low, high): (f64, f64), decimals: usize) -> String {
    let largest = low.abs().max(high.abs());
    let integer_digits = format!("{largest:.decimals$}")
        .split('.')
        .next()
        .map_or(1, str::len);
    let sign = if low < 0.0 { "-" } else { "" };
    let fraction = if decimals > 0 {
        format!(".{}", "8".repeat(decimals))
    } else {
        String::new()
    };
    format!("{sign}{}{fraction}", "8".repeat(integer_digits))
}

/// `number` without trailing zeros after its decimal point.
fn trim_zeros(number: &str) -> &str {
    if number.contains('.') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}

/// The bits of the NaN that marks a null in a column, unlike the NaN of arithmetic.
const NULL_BITS: u64 = 0x7ff8_0000_0000_0b1b;

/// Rows of a column summarized in one group, so that a query over many rows reads
/// their summaries instead of each value.
pub(crate) const BLOCK: usize = 256;

/// What a group of [`BLOCK`] rows of a lane holds, so that a query over many rows reads
/// the groups instead of each value: the lowest and highest finite value and where they
/// are, and how many are not finite, e.g. null, which a plot shows as a gap. With its
/// [`Moments`] it also gives the mean and the variance by count and by time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Summary {
    pub(crate) min: f64,
    pub(crate) max: f64,
    /// The nanoseconds the finite values held until the next row, the weight of the
    /// moments by time.
    held: f64,
    /// The first finite value, which keeps the sums of squares precise for values far
    /// from zero: as an `f32`, as any value near the others does.
    shift: f32,
    /// Where the first lowest and highest value are in their group, kept for the
    /// summary of a group only.
    pub(crate) min_at: u8,
    pub(crate) max_at: u8,
    /// The values that are not finite, at most `u16::MAX`.
    pub(crate) gaps: u16,
}

/// The sums of the finite values of a group less the shift of its [`Summary`] and of
/// their squares, by count and weighted by the time each held. Kept apart from the
/// summaries, which a plot reads alone.
type Moments = [f64; 4];

// 128 of each fill a block: 64 bytes per 2 KiB of values
const _: () = assert!(size_of::<Summary>() == 32 && size_of::<Moments>() == 32);

impl Summary {
    const NONE: Summary = Summary {
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        held: 0.0,
        shift: 0.0,
        min_at: 0,
        max_at: 0,
        gaps: 0,
    };

    /// Adds `value` of the row `at` in its group, with its `moments`.
    fn add(&mut self, moments: &mut Moments, value: f64, at: usize) {
        if value.is_finite() && !self.has_values() {
            self.shift = value.clamp(f32::MIN.into(), f32::MAX.into()) as f32;
        }
        self.bound(value, at);
        if value.is_finite() {
            let value = value - f64::from(self.shift);
            moments[0] += value;
            moments[1] += value * value;
        }
    }

    /// Adds `value` of the row `at` to the lowest, highest and gaps only.
    fn bound(&mut self, value: f64, at: usize) {
        if !value.is_finite() {
            self.gaps = self.gaps.saturating_add(1);
            return;
        }
        if value < self.min {
            (self.min, self.min_at) = (value, at as u8);
        }
        if value > self.max {
            (self.max, self.max_at) = (value, at as u8);
        }
    }

    /// Adds the nanoseconds `held` that `value` of a row of the group held, with its
    /// `moments`.
    fn hold(&mut self, moments: &mut Moments, value: f64, held: u64) {
        if value.is_finite() {
            let (value, held) = (value - f64::from(self.shift), held as f64);
            self.held += held;
            moments[2] += value * held;
            moments[3] += value * value * held;
        }
    }

    /// Adds the lowest, highest and gaps of `other`.
    fn merge(&mut self, other: Summary) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.gaps = self.gaps.saturating_add(other.gaps);
    }

    /// The sums of the finite values of a whole group with its `moments`, by count and
    /// by the time they held.
    fn sums(&self, &[values, squares, held_values, held_squares]: &Moments) -> [Sums; 2] {
        let shift = self.has_values().then_some(f64::from(self.shift));
        let by_count = Sums {
            shift,
            weight: (BLOCK - usize::from(self.gaps)) as f64,
            values,
            squares,
        };
        let by_time = Sums {
            shift,
            weight: self.held,
            values: held_values,
            squares: held_squares,
        };
        [by_count, by_time]
    }

    /// Whether a finite value was added.
    pub fn has_values(&self) -> bool {
        self.min <= self.max
    }
}

/// The rows of the groups of `size` rows, e.g. [`BLOCK`], that `rows` cover in whole, of
/// a column whose first row is the `first_row`th of all, and the first of those groups
/// among the groups held.
fn whole(first_row: usize, rows: Range<usize>, size: usize) -> (Range<usize>, usize) {
    let start = match (first_row + rows.start) % size {
        0 => rows.start,
        into => (rows.start + size - into).min(rows.end),
    };
    let end = start + (rows.end - start) / size * size;
    let group = (first_row + start) / size - first_row / size;
    (start..end, group)
}

/// `rows` of a column whose first row is the `first_row`th of all in pieces, none
/// empty: the rows before the groups they cover in whole, each of those groups, and
/// the rows after; with whether the piece is a whole group.
pub(crate) fn cut(
    first_row: usize,
    rows: Range<usize>,
) -> impl DoubleEndedIterator<Item = (Range<usize>, bool)> {
    let (whole, _) = whole(first_row, rows.clone(), BLOCK);
    let groups = (whole.clone().step_by(BLOCK)).map(|start| (start..start + BLOCK, true));
    std::iter::once((rows.start..whole.start, false))
        .chain(groups)
        .chain(std::iter::once((whole.end..rows.end, false)))
        .filter(|(piece, _)| !piece.is_empty())
}

/// The chunks of digests that hold some of the absolute `rows`.
fn chunks(rows: Range<usize>) -> usize {
    rows.end.div_ceil(CHUNK).saturating_sub(rows.start / CHUNK)
}

/// What the blocks of `groups` count, of a column of `rows` from the `first_row`th of
/// all with `dropped_rows` more dropped: the rows before a new block takes the rows
/// left in the group under way, then those of the groups with room.
pub(crate) fn count_groups<T: Copy>(
    groups: &Blocks<T>,
    (first_row, rows, dropped_rows): (usize, usize, usize),
) -> Count {
    let dropped = (first_row + dropped_rows) / BLOCK - first_row / BLOCK;
    let count = groups.count(dropped);
    let into = (first_row + rows) % BLOCK;
    Count {
        rows: ((BLOCK - into) % BLOCK).saturating_add(count.rows.saturating_mul(BLOCK)),
        ..count
    }
}

/// What [`Numbers::fold`] finds in some rows of a lane: how many values are finite and
/// how many not, and the lowest and highest finite value with its row, the first of
/// equal ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fold {
    pub count: usize,
    pub gaps: usize,
    pub min: (f64, usize),
    pub max: (f64, usize),
}

impl Fold {
    pub(crate) const NONE: Fold = Fold {
        count: 0,
        gaps: 0,
        min: (f64::INFINITY, 0),
        max: (f64::NEG_INFINITY, 0),
    };
}

/// The lowest and highest finite of `values` and how many are not finite; all are
/// finite if `finite`, e.g. the rows of a group without gaps, which saves the checks.
/// `min` and `max` in one fold compile to vector instructions, a `<` does not.
fn extremes(values: &[f64], finite: bool) -> (f64, f64, usize) {
    // `min` and `max` pass over NaN, which stands for a value that is not finite
    let bounds = |(low, high): (f64, f64), value: f64| (low.min(value), high.max(value));
    let none = (f64::INFINITY, f64::NEG_INFINITY);
    if finite {
        // selects in four columns, which compile to `minpd` and `maxpd` where no NaN is
        // to pass over
        let (mut low, mut high) = ([f64::INFINITY; 4], [f64::NEG_INFINITY; 4]);
        let (chunks, rest) = values.as_chunks::<4>();
        let rest = rest.iter().map(|&value| (value, value));
        for chunk in chunks {
            for i in 0..4 {
                low[i] = if chunk[i] < low[i] { chunk[i] } else { low[i] };
                high[i] = if chunk[i] > high[i] {
                    chunk[i]
                } else {
                    high[i]
                };
            }
        }
        let columns = low.into_iter().zip(high).chain(rest);
        let (low, high) = columns.fold(none, |(l, h), (low, high)| (l.min(low), h.max(high)));
        return (low, high, 0);
    }
    let gaps = values.iter().filter(|value| !value.is_finite()).count();
    let values = (values.iter()).map(|&value| if value.is_finite() { value } else { f64::NAN });
    let (low, high) = values.fold(none, bounds);
    (low, high, gaps)
}

/// The integers of a column kept exactly, once one cannot be kept as a float.
#[derive(Clone, Debug, PartialEq)]
enum Exact {
    None,
    Int(Blocks<i64>),
    Uint(Blocks<u64>),
}

/// A column of numbers or bools in rows of `lanes` values each, e.g. the elements of
/// an array. Values are kept as floats for plotting, nulls as a marked NaN. Integers
/// beyond 2^53 are kept exactly too: as `i64`, or as `u64` once one is above
/// `i64::MAX`. A column switches to floats with its first float.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Numbers {
    kind: Option<NumberKind>,
    values: Blocks<f64>,
    exact: Exact,
    /// Whether a negative integer arrived, so the integers cannot become unsigned.
    negative: bool,
    /// The values in a row, none for arrays without elements.
    lanes: usize,
    /// The number of rows dropped from the front.
    first_row: usize,
    /// The lowest and highest of all rows per lane, and their gaps.
    extents: Vec<Summary>,
    /// The summary of each [`BLOCK`] of rows, a row of one per lane, from the group of
    /// the first row on: the one of the first row also holds the rows dropped.
    groups: Blocks<Summary>,
    /// The moments of each group, beside its summary.
    moments: Blocks<Moments>,
    /// The digests of the chunks, a slot per lane.
    digests: Chunks,
}

impl Default for Numbers {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Numbers {
    pub fn new(lanes: usize) -> Self {
        Self {
            first_row: 0,
            kind: None,
            values: Blocks::new(lanes),
            exact: Exact::None,
            negative: false,
            lanes,
            extents: vec![Summary::NONE; lanes],
            groups: Blocks::new(lanes),
            moments: Blocks::new(lanes),
            digests: Chunks::default(),
        }
    }

    /// The number of values in a row.
    pub fn lanes(&self) -> usize {
        self.lanes
    }

    /// The number of rows, also of rows without values.
    pub fn rows(&self) -> usize {
        self.values.len()
    }

    /// The kind of the numbers, or `None` while all are null.
    pub fn kind(&self) -> Option<NumberKind> {
        self.kind
    }

    /// Whether the value of `row` in the first lane is null.
    #[cfg(test)]
    pub fn is_null(&self, row: usize) -> bool {
        row < self.rows() && self.value(row, 0).to_bits() == NULL_BITS
    }

    /// The value of `row` in `lane` as a float for plotting, NaN for null.
    pub fn value(&self, row: usize, lane: usize) -> f64 {
        *self.values.at(row, lane)
    }

    /// The values of `rows` in `lane`, read a block at a time, see [`Blocks::lane`].
    pub(crate) fn lane(&self, lane: usize, rows: Range<usize>) -> impl Iterator<Item = f64> {
        self.values.lane(rows, lane).copied()
    }

    /// The values of `rows` in `lane` with their `times`, read a block at a time, see
    /// [`Blocks::lane`].
    pub(crate) fn timed<'a>(
        &'a self,
        times: &'a Blocks<u64>,
        lane: usize,
        rows: Range<usize>,
    ) -> impl Iterator<Item = (u64, f64)> + 'a {
        let lanes = self.lanes;
        (times.beside(&self.values, rows)).flat_map(move |(times, values)| {
            let values = values[lane..].iter().step_by(lanes);
            times.iter().copied().zip(values.copied())
        })
    }

    pub fn get(&self, row: usize, lane: usize) -> Number {
        self.number(self.value(row, lane), row, lane)
    }

    /// The number of `row` in `lane` whose `value` is known, e.g. the lowest of a fold:
    /// a float is not read again, which costs a cache miss far from the rows read last.
    pub(crate) fn number(&self, value: f64, row: usize, lane: usize) -> Number {
        if value.to_bits() == NULL_BITS {
            return Number::Null;
        }
        match (self.kind, &self.exact) {
            (None, _) => Number::Null,
            (Some(NumberKind::Float), _) => Number::Float(value),
            (Some(NumberKind::Bool), _) => Number::Bool(value != 0.0),
            (Some(NumberKind::Integer), Exact::None) => Number::Int(value as i64),
            (Some(NumberKind::Integer), Exact::Int(exact)) => Number::Int(*exact.at(row, lane)),
            (Some(NumberKind::Integer), Exact::Uint(exact)) => Number::Uint(*exact.at(row, lane)),
        }
    }

    /// The lowest and highest finite value of all rows in `lane`, `None` if there is
    /// none.
    pub fn range(&self, lane: usize) -> Option<(f64, f64)> {
        let extent = self.extents.get(lane)?;
        extent.has_values().then_some((extent.min, extent.max))
    }

    /// The lowest and highest finite value of all lanes, `None` if there is none.
    pub fn total_range(&self) -> Option<(f64, f64)> {
        let mut total = Summary::NONE;
        for extent in &self.extents {
            total.merge(*extent);
        }
        total.has_values().then_some((total.min, total.max))
    }

    /// The group of `row` among the groups held.
    fn group_of(&self, row: usize) -> usize {
        (self.first_row + row) / BLOCK - self.first_row / BLOCK
    }

    /// The summary of the group of `row` in `lane`.
    fn summary(&self, row: usize, lane: usize) -> &Summary {
        self.groups.at(self.group_of(row), lane)
    }

    /// `rows` in pieces, see [`cut`], each whole group with its summary in `lane`.
    pub(crate) fn pieces(
        &self,
        lane: usize,
        rows: Range<usize>,
    ) -> impl DoubleEndedIterator<Item = (Range<usize>, Option<&Summary>)> {
        cut(self.first_row, rows).map(move |(piece, whole)| {
            let summary = whole.then(|| self.summary(piece.start, lane));
            (piece, summary)
        })
    }

    /// The sums by count of the finite values of the whole group of `row` in `lane`.
    pub(crate) fn counted(&self, row: usize, lane: usize) -> Sums {
        let group = self.group_of(row);
        let [counted, _] = self
            .groups
            .at(group, lane)
            .sums(self.moments.at(group, lane));
        counted
    }

    /// Whether the rows of the whole group of `row` hold one value in each of `lanes`,
    /// by their summaries, which do not tell exact integers apart.
    pub(crate) fn uniform(&self, row: usize, mut lanes: Range<usize>) -> bool {
        matches!(self.exact, Exact::None)
            && lanes.all(|lane| {
                let summary = self.summary(row, lane);
                summary.gaps == 0 && summary.min == summary.max
            })
    }

    /// The finite values of `rows` in `lane`, the others, and the rows of the lowest
    /// and highest, the first of equal ones. The groups of rows they cover in whole are
    /// read from their summaries; the rows at the edges value by value, and only where
    /// the summary of their group holds a gap or may beat those of the whole groups.
    pub(crate) fn fold(&self, lane: usize, rows: std::ops::Range<usize>) -> Fold {
        let mut fold = Fold::NONE;
        // the rows the lowest and highest are in; none to search, at the row, where a
        // summary knows the row
        let (mut min_in, mut max_in) = (0..0, 0..0);
        let (whole, first_group) = whole(self.first_row, rows.clone(), BLOCK);
        let mut row = whole.start;
        let groups = self
            .groups
            .lane(first_group..first_group + whole.len() / BLOCK, lane);
        groups.for_each(|block| {
            fold.count += BLOCK - usize::from(block.gaps);
            fold.gaps += usize::from(block.gaps);
            if block.min < fold.min.0 {
                let at = row + usize::from(block.min_at);
                (fold.min.0, min_in) = (block.min, at..at);
            }
            if block.max > fold.max.0 {
                let at = row + usize::from(block.max_at);
                (fold.max.0, max_in) = (block.max, at..at);
            }
            row += BLOCK;
        });
        for (edge, earlier) in [
            (rows.start..whole.start, true),
            (whole.end..rows.end, false),
        ] {
            if edge.is_empty() {
                continue;
            }
            // the edge before the blocks wins a tie with them
            let lower = |value: f64| {
                value < fold.min.0 || earlier && value == fold.min.0 && value.is_finite()
            };
            let higher = |value: f64| {
                value > fold.max.0 || earlier && value == fold.max.0 && value.is_finite()
            };
            let of_block = self.summary(edge.start, lane);
            // the group's first lowest and highest are the edge's where they lie in it
            let group = (self.first_row + edge.start) / BLOCK * BLOCK;
            let in_edge = |at: u8| {
                let row = (group + usize::from(at)).checked_sub(self.first_row);
                row.is_some_and(|row| edge.contains(&row))
            };
            let (min_in_edge, max_in_edge) = (in_edge(of_block.min_at), in_edge(of_block.max_at));
            let finite = of_block.gaps == 0;
            let read = !finite
                || lower(of_block.min) && !min_in_edge
                || higher(of_block.max) && !max_in_edge;
            let (min, max, gaps) = match (read, self.lanes) {
                (false, _) => (
                    if min_in_edge {
                        of_block.min
                    } else {
                        f64::INFINITY
                    },
                    if max_in_edge {
                        of_block.max
                    } else {
                        f64::NEG_INFINITY
                    },
                    0,
                ),
                // a group lies in one block of values
                (true, 1) => extremes(self.values.items(edge.clone()), finite),
                (true, _) => {
                    // the values of the lane side by side, fewer than a group
                    let mut values = [0.0; BLOCK];
                    let lane = values.iter_mut().zip(self.lane(lane, edge.clone()));
                    lane.for_each(|(slot, value)| *slot = value);
                    extremes(&values[..edge.len()], finite)
                }
            };
            fold.count += edge.len() - gaps;
            fold.gaps += gaps;
            let place = |value: f64, (of, at): (f64, u8)| {
                let row = (group + usize::from(at)).checked_sub(self.first_row);
                match row.filter(|row| value == of && edge.contains(row)) {
                    Some(row) => (of, row..row),
                    None => (value, edge.clone()),
                }
            };
            if lower(min) {
                (fold.min.0, min_in) = place(min, (of_block.min, of_block.min_at));
            }
            if higher(max) {
                (fold.max.0, max_in) = place(max, (of_block.max, of_block.max_at));
            }
        }
        // with the value as its row holds it, e.g. -0.0 where 0.0 was the lowest
        let first = |of: f64, rows: Range<usize>| {
            let found = match self.lanes {
                // an edge lies in one block of values
                1 => (self.values.items(rows.clone()).iter()).position(|&value| value == of),
                _ => self.lane(lane, rows.clone()).position(|value| value == of),
            };
            let row = rows.start + found.unwrap_or(0);
            found.map_or((of, row), |_| (self.value(row, lane), row))
        };
        fold.min = first(fold.min.0, min_in);
        fold.max = first(fold.max.0, max_in);
        fold
    }

    /// The first finite value of `rows` in `lane` with its row, or the last one if
    /// `last`. Whole groups without one are passed over by their summary.
    pub(crate) fn first(
        &self,
        lane: usize,
        rows: Range<usize>,
        last: bool,
    ) -> Option<(f64, usize)> {
        let finite =
            |row: usize| Some((self.value(row, lane), row)).filter(|(value, _)| value.is_finite());
        // mostly the row at the end that is read first is finite
        if let found @ Some(_) = finite(if last { rows.end - 1 } else { rows.start }) {
            return found;
        }
        let finite_in = |(_, summary): &(_, Option<&Summary>)| {
            summary.is_none_or(|summary| usize::from(summary.gaps) < BLOCK)
        };
        let mut pieces = (self.pieces(lane, rows).filter(finite_in)).map(|(piece, _)| piece);
        match last {
            false => pieces.find_map(|mut piece| piece.find_map(finite)),
            true => pieces.rev().find_map(|piece| piece.rev().find_map(finite)),
        }
    }

    /// The sums of the finite values of `rows` in `lane` by count and by the time each
    /// held until the next row, at most until `stop`; the newest holds none. The groups
    /// `rows` cover in whole with the row after them are read from their summaries, the
    /// rows at the edges value by value.
    pub(crate) fn sums(
        &self,
        times: &Blocks<u64>,
        lane: usize,
        rows: Range<usize>,
        stop: u64,
    ) -> [Sums; 2] {
        let mut sums = [Sums::default(); 2];
        // a group holds until the row after it, which the summary does not limit
        let (whole, group) = whole(self.first_row, rows.start..rows.end - 1, BLOCK);
        self.add_sums(times, lane, rows.start..whole.start, stop, &mut sums);
        let groups = group..group + whole.len() / BLOCK;
        let lanes = self.lanes;
        (self.groups.beside(&self.moments, groups)).for_each(|(summaries, moments)| {
            let moments = moments[lane..].iter().step_by(lanes);
            for (summary, moments) in summaries[lane..].iter().step_by(lanes).zip(moments) {
                for (sums, of_group) in sums.iter_mut().zip(summary.sums(moments)) {
                    sums.merge(of_group);
                }
            }
        });
        self.add_sums(times, lane, whole.end..rows.end, stop, &mut sums);
        sums
    }

    /// Adds the finite values of `rows` in `lane` to the sums by count and by the time
    /// each held, as [`Numbers::sums`].
    fn add_sums(
        &self,
        times: &Blocks<u64>,
        lane: usize,
        rows: Range<usize>,
        stop: u64,
        [by_count, by_time]: &mut [Sums; 2],
    ) {
        let next = times.get(rows.end).copied().unwrap_or(0);
        let mut hold = |(time, value): (u64, f64), next: u64| {
            by_time.add(value, next.min(stop).saturating_sub(time) as f64);
        };
        // a finite value with its time, which holds until the next row
        let mut holds = None;
        self.timed(times, lane, rows).for_each(|(time, value)| {
            if let Some(held) = holds.take() {
                hold(held, time);
            }
            if value.is_finite() {
                by_count.add(value, 1.0);
                holds = Some((time, value));
            }
        });
        if let Some(held) = holds {
            hold(held, next);
        }
    }

    /// The digest of the finite values of `rows` in `lane`: of the chunks they cover in
    /// whole by the digests kept of them, built when first asked for, and of the other
    /// rows value by value. Asks for the digests to be kept, see [`Chunks`].
    pub(crate) fn digest(&self, lane: usize, rows: Range<usize>) -> Digest {
        let finite = |rows| {
            self.lane(lane, rows)
                .filter(|value: &f64| value.is_finite())
        };
        let (whole, first) = match self.digests.ask() {
            true => whole(self.first_row, rows.clone(), CHUNK),
            false => (rows.end..rows.end, 0),
        };
        let chunks = (whole.clone().step_by(CHUNK).enumerate()).map(|(index, start)| {
            let slot = (first + index) * self.lanes + lane;
            let build = || Digest::of(CHUNK_DELTA, [], finite(start..start + CHUNK));
            self.digests.get(slot, build)
        });
        let edges = finite(rows.start..whole.start).chain(finite(whole.end..rows.end));
        Digest::of(DELTA, chunks, edges)
    }

    /// Whether the digest of each chunk and lane is built, `None` while not kept.
    #[cfg(test)]
    pub(crate) fn built_digests(&self) -> Option<Vec<bool>> {
        self.digests.built()
    }

    /// Keeps the digests of the chunks if a query asked for them, before the memory is
    /// counted, which then holds them.
    pub(crate) fn keep_digests(&mut self) {
        let chunks = chunks(self.first_row..self.first_row + self.rows());
        self.digests.keep(chunks * self.lanes);
    }

    /// Appends `rows` rows of nulls.
    pub fn push_nulls(&mut self, rows: usize) {
        let lanes = self.lanes;
        for _ in 0..rows {
            (self.values).push(std::iter::repeat_n(f64::from_bits(NULL_BITS), lanes));
            match &mut self.exact {
                Exact::None => {}
                Exact::Int(exact) => exact.push(std::iter::repeat_n(0, lanes)),
                Exact::Uint(exact) => exact.push(std::iter::repeat_n(0, lanes)),
            }
            self.add_to_groups(self.first_row + self.rows() - 1);
        }
    }

    /// Appends a row of `numbers`, one per lane, or nothing if one does not mix with
    /// the others or with the numbers so far.
    pub fn push_row(&mut self, numbers: &[Number]) -> Result<(), String> {
        debug_assert_eq!(numbers.len(), self.lanes);
        let (mut kind, mut negative) = (self.kind, self.negative);
        let mut unsigned = matches!(self.exact, Exact::Uint(_));
        let mut beyond_float = false;
        for &number in numbers {
            let name = |kind: Option<NumberKind>| kind.map_or("null", NumberKind::name);
            kind = match (kind, number) {
                (_, Number::Null) => kind,
                (None | Some(NumberKind::Bool), Number::Bool(_)) => Some(NumberKind::Bool),
                (Some(NumberKind::Bool), _) | (Some(_), Number::Bool(_)) => {
                    return Err(format!(
                        "expected {}, got {}",
                        name(kind),
                        number.kind_name()
                    ));
                }
                (_, Number::Float(_)) | (Some(NumberKind::Float), _) => Some(NumberKind::Float),
                (_, Number::Int(value)) => {
                    if unsigned {
                        return Err(format!(
                            "{number} does not fit in 64 bits with the other integers of the trace"
                        ));
                    }
                    negative = true;
                    beyond_float |= value.unsigned_abs() > 1 << 53;
                    Some(NumberKind::Integer)
                }
                (_, Number::Uint(value)) => {
                    if value > i64::MAX as u64 {
                        if negative {
                            return Err(format!(
                                "{number} does not fit in 64 bits with the other integers of the trace"
                            ));
                        }
                        unsigned = true;
                    }
                    beyond_float |= value > 1 << 53;
                    Some(NumberKind::Integer)
                }
            };
        }
        self.kind = kind;
        self.negative = negative;
        if kind != Some(NumberKind::Integer) {
            self.exact = Exact::None;
        } else if unsigned && !matches!(self.exact, Exact::Uint(_)) {
            let exact = match &self.exact {
                Exact::Int(exact) => exact.map(|value| value as u64),
                _ => self.values.map(|value| value as u64),
            };
            self.exact = Exact::Uint(exact);
        } else if beyond_float && matches!(self.exact, Exact::None) {
            self.exact = Exact::Int(self.values.map(|value| value as i64));
        }

        self.values.push(numbers.iter().map(|&number| match number {
            Number::Null => f64::from_bits(NULL_BITS),
            number => number.as_f64(),
        }));
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.push(numbers.iter().map(|&number| match number {
                Number::Int(value) => value,
                Number::Uint(value) => value as i64,
                _ => 0,
            })),
            Exact::Uint(exact) => exact.push(numbers.iter().map(|&number| match number {
                Number::Uint(value) => value,
                _ => 0,
            })),
        }
        self.add_to_groups(self.first_row + self.rows() - 1);
        Ok(())
    }

    /// Moves the last row to `row`, after the rows before it, e.g. a sample that
    /// arrived late, with `times` of all rows moved already.
    pub fn move_last_row_to(&mut self, row: usize, times: &Blocks<u64>) {
        self.values.rotate_tail(row);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.rotate_tail(row),
            Exact::Uint(exact) => exact.rotate_tail(row),
        }
        // the rows of the chunk of `row` and those after moved
        let chunk = (self.first_row + row) / CHUNK - self.first_row / CHUNK;
        (self.digests).drop_front(0, chunk * self.lanes..usize::MAX);
        // from the group of the row before, which now holds until the row moved
        let first_group = (self.first_row + row.saturating_sub(1)) / BLOCK;
        for group in first_group - self.first_row / BLOCK..self.groups.len() {
            self.groups.row_mut(group).fill(Summary::NONE);
            self.moments.row_mut(group).fill(Moments::default());
        }
        // the dropped rows of the first group are gone
        let start = (first_group * BLOCK).max(self.first_row) - self.first_row;
        for row in start..self.rows() {
            self.add_to_groups(self.first_row + row);
            if row > start {
                self.add_held(row, times);
            }
        }
    }

    /// Adds the time the row before the last held until the last, by `times` of all
    /// rows, to its summaries.
    pub(crate) fn hold(&mut self, times: &Blocks<u64>) {
        if let Some(last) = self.rows().checked_sub(1) {
            self.add_held(last, times);
        }
    }

    /// Adds the time the row before `row` held until it, by `times` of all rows, to the
    /// summaries of its group.
    fn add_held(&mut self, row: usize, times: &Blocks<u64>) {
        let Some(before) = row.checked_sub(1) else {
            return;
        };
        let held = times[row] - times[before];
        let group = self.group_of(before);
        let summaries = self.groups.row_mut(group).iter_mut();
        let moments = summaries.zip(self.moments.row_mut(group));
        for ((summary, moments), value) in moments.zip(self.values.row(before)) {
            summary.hold(moments, *value, held);
        }
    }

    /// Drops the first `rows` rows. The groups they empty are dropped, the others read
    /// only the rows that are left.
    pub(crate) fn drop_front(&mut self, rows: usize) {
        let (first_group, first_chunk) = (self.first_row / BLOCK, self.first_row / CHUNK);
        self.values.drop_front(rows);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.drop_front(rows),
            Exact::Uint(exact) => exact.drop_front(rows),
        }
        self.first_row += rows;
        (self.groups).drop_front(self.first_row / BLOCK - first_group);
        (self.moments).drop_front(self.first_row / BLOCK - first_group);
        // a chunk partly dropped is read by its rows
        let dropped = (self.first_row / CHUNK - first_chunk) * self.lanes;
        let partly = match self.first_row % CHUNK {
            0 => 0..0,
            _ => 0..self.lanes,
        };
        self.digests.drop_front(dropped, partly);
        // the extents of the groups that start at a row left, and of the rows before them
        let aligned = self.first_row.next_multiple_of(BLOCK);
        let loose = (aligned - self.first_row).min(self.rows());
        self.extents.fill(Summary::NONE);
        for row in 0..loose {
            for (extent, value) in self.extents.iter_mut().zip(self.values.row(row)) {
                extent.bound(*value, 0);
            }
        }
        for group in usize::from(aligned != self.first_row)..self.groups.len() {
            for (extent, group) in self.extents.iter_mut().zip(self.groups.row(group)) {
                extent.merge(*group);
            }
        }
    }

    /// What the blocks count with `dropped_rows` more rows dropped.
    pub(crate) fn count(&self, dropped_rows: usize) -> Count {
        let mut count = self.values.count(dropped_rows);
        match &self.exact {
            Exact::None => {}
            Exact::Int(exact) => count = count.plus(exact.count(dropped_rows)),
            Exact::Uint(exact) => count = count.plus(exact.count(dropped_rows)),
        }
        let rows = (self.first_row, self.rows(), dropped_rows);
        let end = self.first_row + self.rows();
        let kept = chunks(self.first_row + dropped_rows..end) * self.lanes;
        let next = match end % CHUNK {
            0 => self.lanes,
            _ => 0,
        };
        (count.plus(count_groups(&self.groups, rows)))
            .plus(count_groups(&self.moments, rows))
            .plus(self.digests.count(kept, next))
    }

    /// Adds the values of the absolute `row`, the last row or the next one of the
    /// groups, to the summaries.
    fn add_to_groups(&mut self, row: usize) {
        let group = row / BLOCK - self.first_row / BLOCK;
        if self.groups.len() <= group {
            (self.groups).push(std::iter::repeat_n(Summary::NONE, self.lanes));
            (self.moments).push(std::iter::repeat_n(Moments::default(), self.lanes));
        }
        let chunks = chunks(self.first_row..row + 1);
        self.digests.hold(chunks * self.lanes);
        let values = self.values.row(row - self.first_row);
        let summaries = self.groups.row_mut(group).iter_mut();
        let summaries = summaries
            .zip(self.moments.row_mut(group))
            .zip(&mut self.extents);
        for (value, ((summary, moments), total)) in values.iter().zip(summaries) {
            summary.add(moments, *value, row % BLOCK);
            total.bound(*value, 0);
        }
    }
}

#[cfg(test)]
mod tests;
