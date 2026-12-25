//! Columns of numbers or bools that keep integers exact: a column holds `i64`, or `u64`
//! once an integer above `i64::MAX` arrives, and switches to `f64` with the first float.

use super::blocks::{Blocks, Count};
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
const BLOCK: usize = 256;

/// What a group of [`BLOCK`] rows of a lane holds, so that a query over many rows reads
/// the groups instead of each value: the lowest and highest finite value, and how many
/// are not finite, e.g. null, which a plot shows as a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Summary {
    min: f64,
    max: f64,
    /// The values that are not finite, at most `u16::MAX`.
    gaps: u16,
}

impl Summary {
    const NONE: Summary = Summary {
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        gaps: 0,
    };

    fn add(&mut self, value: f64) {
        if !value.is_finite() {
            self.gaps = self.gaps.saturating_add(1);
            return;
        }
        if value < self.min {
            self.min = value;
        }
        if value > self.max {
            self.max = value;
        }
    }

    /// Adds the lowest, highest and gaps of `other`.
    fn merge(&mut self, other: Summary) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.gaps = self.gaps.saturating_add(other.gaps);
    }

    /// Whether a finite value was added.
    fn has_values(&self) -> bool {
        self.min <= self.max
    }
}

/// The rows of the groups of [`BLOCK`] rows that `rows` cover in whole, of a column
/// whose first row is the `first_row`th of all, and the first of those groups among
/// the groups held.
fn whole(first_row: usize, rows: Range<usize>) -> (Range<usize>, usize) {
    let start = match (first_row + rows.start) % BLOCK {
        0 => rows.start,
        into => (rows.start + BLOCK - into).min(rows.end),
    };
    let end = start + (rows.end - start) / BLOCK * BLOCK;
    let group = (first_row + start) / BLOCK - first_row / BLOCK;
    (start..end, group)
}

/// What the blocks of `groups` count, of a column of `rows` from the `first_row`th of
/// all with `dropped_rows` more dropped: the rows before a new block takes the rows
/// left in the group under way, then those of the groups with room.
fn count_groups(
    groups: &Blocks<Summary>,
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

    /// Hands the values of `rows` in `lane` with their `times` to `visit`, a part at a
    /// time that lies in one block of each: those of a column of one lane as stored,
    /// those of a lane of more copied side by side, as [`Self::edge`] does.
    pub(crate) fn scan(
        &self,
        times: &Blocks<u64>,
        lane: usize,
        rows: Range<usize>,
        visit: &mut dyn FnMut(&[u64], &[f64]),
    ) {
        // a block of values holds at most a group of rows of two lanes
        let mut copied = [0.0; BLOCK];
        for (times, values) in times.beside(&self.values, rows) {
            match self.lanes {
                1 => visit(times, values),
                lanes => {
                    let values = values[lane..].iter().step_by(lanes);
                    copied
                        .iter_mut()
                        .zip(values)
                        .for_each(|(slot, value)| *slot = *value);
                    visit(times, &copied[..times.len()]);
                }
            }
        }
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

    /// The first row of `rows` whose number in `lane` differs from the one of `row`, else
    /// their end. A null is the same as a null, a NaN of arithmetic the same as none.
    pub(crate) fn change(&self, lane: usize, row: usize, rows: Range<usize>) -> usize {
        let (value, start) = (self.value(row, lane), rows.start);
        let end = match value.to_bits() {
            NULL_BITS => (self.values).find(rows, lane, |other| other.to_bits() != NULL_BITS),
            _ => self.values.find(rows, lane, |&other| other != value),
        };
        // integers beyond 2^53 may share a float
        match &self.exact {
            Exact::None => end,
            Exact::Int(exact) => {
                let value = *exact.at(row, lane);
                exact.find(start..end, lane, |&other| other != value)
            }
            Exact::Uint(exact) => {
                let value = *exact.at(row, lane);
                exact.find(start..end, lane, |&other| other != value)
            }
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

    /// `rows` in pieces, none empty: the rows before the groups they cover in whole,
    /// each of those groups with its summary in `lane`, and the rows after.
    fn pieces(
        &self,
        lane: usize,
        rows: Range<usize>,
    ) -> impl DoubleEndedIterator<Item = (Range<usize>, Option<&Summary>)> {
        let (whole, _) = whole(self.first_row, rows.clone());
        let groups = (whole.clone().step_by(BLOCK))
            .map(move |start| (start..start + BLOCK, Some(self.summary(start, lane))));
        std::iter::once((rows.start..whole.start, None))
            .chain(groups)
            .chain(std::iter::once((whole.end..rows.end, None)))
            .filter(|(piece, _)| !piece.is_empty())
    }

    /// The finite values of `rows` in `lane`, the others, and the rows of the lowest
    /// and highest, the first of equal ones. The groups of rows they cover in whole are
    /// read from their summaries, the rows at the edges value by value; the row of the
    /// lowest and of the highest is sought in the one piece that holds it.
    pub(crate) fn fold(&self, lane: usize, rows: Range<usize>) -> Fold {
        let mut fold = Fold::NONE;
        // the first pieces that hold the lowest and the highest
        let (mut min_in, mut max_in) = (0..0, 0..0);
        let mut add = |(min, max, gaps): (f64, f64, usize), piece: Range<usize>| {
            fold.count += piece.len() - gaps;
            fold.gaps += gaps;
            if min < fold.min.0 {
                (fold.min.0, min_in) = (min, piece.clone());
            }
            if max > fold.max.0 {
                (fold.max.0, max_in) = (max, piece);
            }
        };
        let (whole, first_group) = whole(self.first_row, rows.clone());
        add(
            self.edge(lane, rows.start..whole.start),
            rows.start..whole.start,
        );
        let mut row = whole.start;
        let groups = self
            .groups
            .lane(first_group..first_group + whole.len() / BLOCK, lane);
        groups.for_each(|group| {
            add((group.min, group.max, group.gaps.into()), row..row + BLOCK);
            row += BLOCK;
        });
        add(self.edge(lane, whole.end..rows.end), whole.end..rows.end);
        // with the value as its row holds it, e.g. -0.0 where 0.0 was the lowest
        let first = |of: f64, rows: Range<usize>| {
            let found = match self.lanes {
                // a piece lies in one block of values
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

    /// The lowest and highest finite value of `rows` in `lane`, which lie in one group,
    /// and how many are not finite.
    fn edge(&self, lane: usize, rows: Range<usize>) -> (f64, f64, usize) {
        if rows.is_empty() {
            return (f64::INFINITY, f64::NEG_INFINITY, 0);
        }
        let finite = self.summary(rows.start, lane).gaps == 0;
        match self.lanes {
            // a group lies in one block of values
            1 => extremes(self.values.items(rows), finite),
            _ => {
                // the values of the lane side by side, fewer than a group
                let mut values = [0.0; BLOCK];
                let lane = values.iter_mut().zip(self.lane(lane, rows.clone()));
                lane.for_each(|(slot, value)| *slot = value);
                extremes(&values[..rows.len()], finite)
            }
        }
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
    /// arrived late.
    pub fn move_last_row_to(&mut self, row: usize) {
        self.values.rotate_tail(row);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.rotate_tail(row),
            Exact::Uint(exact) => exact.rotate_tail(row),
        }
        // from the group of the row
        let first_group = (self.first_row + row) / BLOCK;
        for group in first_group - self.first_row / BLOCK..self.groups.len() {
            self.groups.row_mut(group).fill(Summary::NONE);
        }
        // the dropped rows of the first group are gone
        let start = (first_group * BLOCK).max(self.first_row) - self.first_row;
        for row in start..self.rows() {
            self.add_to_groups(self.first_row + row);
        }
    }

    /// Drops the first `rows` rows. The groups they empty are dropped, the others read
    /// only the rows that are left.
    pub(crate) fn drop_front(&mut self, rows: usize) {
        let first_group = self.first_row / BLOCK;
        self.values.drop_front(rows);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.drop_front(rows),
            Exact::Uint(exact) => exact.drop_front(rows),
        }
        self.first_row += rows;
        (self.groups).drop_front(self.first_row / BLOCK - first_group);
        // the extents of the groups that start at a row left, and of the rows before them
        let aligned = self.first_row.next_multiple_of(BLOCK);
        let loose = (aligned - self.first_row).min(self.rows());
        self.extents.fill(Summary::NONE);
        for row in 0..loose {
            for (extent, value) in self.extents.iter_mut().zip(self.values.row(row)) {
                extent.add(*value);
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
        count.plus(count_groups(&self.groups, rows))
    }

    /// Adds the values of the absolute `row`, the last row or the next one of the
    /// groups, to the summaries.
    fn add_to_groups(&mut self, row: usize) {
        let group = row / BLOCK - self.first_row / BLOCK;
        if self.groups.len() <= group {
            (self.groups).push(std::iter::repeat_n(Summary::NONE, self.lanes));
        }
        let values = self.values.row(row - self.first_row);
        let summaries = self.groups.row_mut(group).iter_mut().zip(&mut self.extents);
        for (value, (summary, total)) in values.iter().zip(summaries) {
            summary.add(*value);
            total.add(*value);
        }
    }
}

#[cfg(test)]
mod tests;
