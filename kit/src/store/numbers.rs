//! Columns of numbers or bools that keep integers exact: a column holds `i64`, or `u64`
//! once an integer above `i64::MAX` arrives, and switches to `f64` with the first float.

use super::growing::{Count, Growing};
use std::fmt;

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

/// Rows of a column summarized in one `Block`, so that plotting many rows reads
/// their blocks instead of each value.
pub const BLOCK: usize = 256;

/// The lowest and highest finite value of some rows, and whether one is not finite,
/// e.g. null, which a plot shows as a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
    pub min: f64,
    pub max: f64,
    pub gap: bool,
}

impl Extent {
    const NONE: Extent = Extent {
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
        gap: false,
    };

    fn add(&mut self, value: f64) {
        if value.is_finite() {
            self.min = self.min.min(value);
            self.max = self.max.max(value);
        } else {
            self.gap = true;
        }
    }

    fn merge(&mut self, other: Extent) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.gap |= other.gap;
    }

    /// Whether a finite value was added.
    pub fn has_values(&self) -> bool {
        self.min <= self.max
    }
}

/// The integers of a column kept exactly, once one cannot be kept as a float.
#[derive(Clone, Debug, PartialEq)]
enum Exact {
    None,
    Int(Growing<i64>),
    Uint(Growing<u64>),
}

/// A column of numbers or bools in rows of `lanes` values each, e.g. the elements of
/// an array. Values are kept as floats for plotting, nulls as a marked NaN. Integers
/// beyond 2^53 are kept exactly too: as `i64`, or as `u64` once one is above
/// `i64::MAX`. A column switches to floats with its first float.
#[derive(Clone, Debug, PartialEq)]
pub struct Numbers {
    kind: Option<NumberKind>,
    values: Growing<f64>,
    exact: Exact,
    /// Whether a negative integer arrived, so the integers cannot become unsigned.
    negative: bool,
    /// The values in a row, none for arrays without elements.
    lanes: usize,
    /// The number of rows, also of rows without values.
    rows: usize,
    /// The number of rows dropped from the front.
    first_row: usize,
    /// The extent of all rows per lane.
    extents: Vec<Extent>,
    /// The extent of each [`BLOCK`] of rows, per lane, from the block of the first row
    /// on: the one of the first row also holds the rows dropped.
    blocks: Vec<Extent>,
}

impl Default for Numbers {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Numbers {
    pub fn new(lanes: usize) -> Self {
        Self {
            rows: 0,
            first_row: 0,
            kind: None,
            values: Growing::default(),
            exact: Exact::None,
            negative: false,
            lanes,
            extents: vec![Extent::NONE; lanes],
            blocks: Vec::new(),
        }
    }

    /// The number of values, of all lanes.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether there is no value.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The number of values in a row.
    pub fn lanes(&self) -> usize {
        self.lanes
    }

    /// The number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The kind of the numbers, or `None` while all are null.
    pub fn kind(&self) -> Option<NumberKind> {
        self.kind
    }

    #[cfg(test)]
    pub fn is_null(&self, index: usize) -> bool {
        self.values
            .get(index)
            .is_some_and(|value| value.to_bits() == NULL_BITS)
    }

    /// The value at `index` as a float for plotting, NaN for null.
    pub fn value(&self, index: usize) -> f64 {
        self.values[index]
    }

    pub fn get(&self, index: usize) -> Number {
        let value = self.values[index];
        if value.to_bits() == NULL_BITS {
            return Number::Null;
        }
        match (self.kind, &self.exact) {
            (None, _) => Number::Null,
            (Some(NumberKind::Float), _) => Number::Float(value),
            (Some(NumberKind::Bool), _) => Number::Bool(value != 0.0),
            (Some(NumberKind::Integer), Exact::None) => Number::Int(value as i64),
            (Some(NumberKind::Integer), Exact::Int(exact)) => Number::Int(exact[index]),
            (Some(NumberKind::Integer), Exact::Uint(exact)) => Number::Uint(exact[index]),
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
        let mut total = Extent::NONE;
        for extent in &self.extents {
            total.merge(*extent);
        }
        total.has_values().then_some((total.min, total.max))
    }

    /// The extent of `rows` in `lane`, read from the blocks they cover in whole.
    pub fn extent(&self, lane: usize, rows: std::ops::Range<usize>) -> Extent {
        let values: &[f64] = &self.values;
        let mut extent = Extent::NONE;
        let mut row = rows.start;
        while row < rows.end {
            let absolute = self.first_row + row;
            if absolute.is_multiple_of(BLOCK) && row + BLOCK <= rows.end {
                let block = absolute / BLOCK - self.first_row / BLOCK;
                extent.merge(self.blocks[block * self.lanes + lane]);
                row += BLOCK;
            } else {
                extent.add(values[row * self.lanes + lane]);
                row += 1;
            }
        }
        extent
    }

    /// Appends `rows` rows of nulls.
    pub fn push_nulls(&mut self, rows: usize) {
        for _ in 0..rows {
            self.values
                .extend_repeat(f64::from_bits(NULL_BITS), self.lanes);
            match &mut self.exact {
                Exact::None => {}
                Exact::Int(exact) => exact.extend_repeat(0, self.lanes),
                Exact::Uint(exact) => exact.extend_repeat(0, self.lanes),
            }
            self.rows += 1;
            self.add_to_blocks(self.first_row + self.rows - 1);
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
                Exact::Int(exact) => exact.iter().map(|&value| value as u64).collect(),
                _ => self.values.iter().map(|&value| value as u64).collect(),
            };
            self.exact = Exact::Uint(exact);
        } else if beyond_float && matches!(self.exact, Exact::None) {
            self.exact = Exact::Int(self.values.iter().map(|&value| value as i64).collect());
        }

        for &number in numbers {
            self.values.push(match number {
                Number::Null => f64::from_bits(NULL_BITS),
                number => number.as_f64(),
            });
            match &mut self.exact {
                Exact::None => {}
                Exact::Int(exact) => exact.push(match number {
                    Number::Int(value) => value,
                    Number::Uint(value) => value as i64,
                    _ => 0,
                }),
                Exact::Uint(exact) => exact.push(match number {
                    Number::Uint(value) => value,
                    _ => 0,
                }),
            }
        }
        self.rows += 1;
        self.add_to_blocks(self.first_row + self.rows - 1);
        Ok(())
    }

    /// Moves the last row to `row`, after the rows before it, e.g. a sample that
    /// arrived late.
    pub fn move_last_row_to(&mut self, row: usize) {
        let start = row * self.lanes;
        self.values.rotate_tail(start, self.lanes);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.rotate_tail(start, self.lanes),
            Exact::Uint(exact) => exact.rotate_tail(start, self.lanes),
        }
        let first_block = (self.first_row + row) / BLOCK;
        self.blocks
            .truncate((first_block - self.first_row / BLOCK) * self.lanes);
        // the dropped rows of the first block are gone
        for row in (first_block * BLOCK).max(self.first_row)..self.first_row + self.rows {
            self.add_to_blocks(row);
        }
    }

    /// Drops the first `rows` rows. The blocks they empty are dropped, the others read
    /// only the rows that are left.
    pub(crate) fn drop_front(&mut self, rows: usize) {
        let first_block = self.first_row / BLOCK;
        self.values.drop_front(rows * self.lanes);
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.drop_front(rows * self.lanes),
            Exact::Uint(exact) => exact.drop_front(rows * self.lanes),
        }
        self.rows -= rows;
        self.first_row += rows;
        let dropped = (self.first_row / BLOCK - first_block) * self.lanes;
        self.blocks.drain(..dropped.min(self.blocks.len()));
        // the extents of the blocks that start at a row left, and of the rows before them
        let aligned = self.first_row.next_multiple_of(BLOCK);
        let loose = (aligned - self.first_row).min(self.rows);
        self.extents.fill(Extent::NONE);
        for row in 0..loose {
            for lane in 0..self.lanes {
                self.extents[lane].add(self.values[row * self.lanes + lane]);
            }
        }
        let skipped = if aligned == self.first_row {
            0
        } else {
            self.lanes
        };
        for (index, block) in self.blocks.iter().enumerate().skip(skipped) {
            self.extents[index % self.lanes].merge(*block);
        }
    }

    /// Moves the values to buffers just large enough for them.
    pub(crate) fn compact(&mut self) {
        self.values.compact();
        match &mut self.exact {
            Exact::None => {}
            Exact::Int(exact) => exact.compact(),
            Exact::Uint(exact) => exact.compact(),
        }
        self.blocks.shrink_to_fit();
    }

    /// What the buffers count with `dropped_rows` more rows dropped.
    pub(crate) fn count(&self, dropped_rows: usize) -> Count {
        let dropped = dropped_rows * self.lanes;
        let mut count = self.values.count(self.lanes, dropped);
        match &self.exact {
            Exact::None => {}
            Exact::Int(exact) => count = count.plus(exact.count(self.lanes, dropped)),
            Exact::Uint(exact) => count = count.plus(exact.count(self.lanes, dropped)),
        }
        // the blocks are held twice, as they are with the copy of a buffer
        let blocks = (self.blocks.capacity() * size_of::<Extent>()) as u64;
        count.plus(Count {
            heap: blocks,
            committed: 2 * blocks,
            next: 2 * blocks,
            compacted: 2 * blocks,
            ..Count::NONE
        })
    }

    /// Adds the values of the absolute `row`, the last row or the next one of the
    /// blocks, to the extents.
    fn add_to_blocks(&mut self, row: usize) {
        let first = (row / BLOCK - self.first_row / BLOCK) * self.lanes;
        if self.blocks.len() <= first {
            self.blocks
                .extend(std::iter::repeat_n(Extent::NONE, self.lanes));
        }
        for lane in 0..self.lanes {
            let value = self.values[(row - self.first_row) * self.lanes + lane];
            self.blocks[first + lane].add(value);
            self.extents[lane].add(value);
        }
    }
}

#[cfg(test)]
mod tests;
