//! A small CBOR reader for what blip receives and records: it splits CBOR sequences
//! into their items and reads values without allocating, borrowing strings from the
//! bytes.

use std::fmt;

/// Why the bytes could not be read, and where.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub at: usize,
    pub what: &'static str,
}

impl Error {
    /// Whether the bytes ended within an item, which more bytes may complete.
    pub fn is_end(&self) -> bool {
        self.what == END
    }
}

/// The [`Error::what`] of bytes that end within an item.
const END: &str = "unexpected end";

/// How many arrays, maps and tags of a message may be inside each other. The readers and
/// the tree of the traces call themselves for each: the deepest message takes less than
/// 256 KiB of stack, of the 1 MiB there is on the web.
const MAX_DEPTH: usize = 128;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.what, self.at)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// The start of a CBOR data item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Head {
    Uint(u64),
    /// A negative integer, `-1 - n`.
    Negative(u64),
    Bytes(Option<u64>),
    Text(Option<u64>),
    Array(Option<u64>),
    Map(Option<u64>),
    Tag(u64),
    Bool(bool),
    Null,
    Undefined,
    Float(f64),
    Break,
    /// Another simple value.
    Simple(u8),
}

/// Reads the items of `bytes` one after another.
#[derive(Clone, Debug, PartialEq)]
pub struct Reader<'b> {
    bytes: &'b [u8],
    pos: usize,
}

impl<'b> Reader<'b> {
    pub fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    /// The bytes read so far: those of the item read, for a reader made at its start.
    pub(crate) fn consumed(&self) -> &'b [u8] {
        &self.bytes[..self.pos]
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn error<T>(&self, what: &'static str) -> Result<T> {
        Err(Error { at: self.pos, what })
    }

    fn take(&mut self, len: usize) -> Result<&'b [u8]> {
        match self.bytes.get(self.pos..self.pos.saturating_add(len)) {
            Some(bytes) => {
                self.pos += len;
                Ok(bytes)
            }
            None => self.error(END),
        }
    }

    /// Takes the `len` bytes of a string, a length that cannot be in memory, e.g. above
    /// 4 GiB on 32 bit platforms, ending the bytes too.
    fn take_string(&mut self, len: u64) -> Result<&'b [u8]> {
        match usize::try_from(len) {
            Ok(len) => self.take(len),
            Err(_) => self.error(END),
        }
    }

    fn uint(&mut self, len: usize) -> Result<u64> {
        let bytes = self.take(len)?;
        Ok(bytes
            .iter()
            .fold(0, |value, &byte| value << 8 | u64::from(byte)))
    }

    /// The next byte without reading it.
    pub fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    /// Reads the head of the next item.
    pub fn head(&mut self) -> Result<Head> {
        let initial = self.take(1)?[0];
        let (major, info) = (initial >> 5, initial & 0x1f);
        let argument = match info {
            0..=23 => Some(u64::from(info)),
            24 => Some(self.uint(1)?),
            25 => Some(self.uint(2)?),
            26 => Some(self.uint(4)?),
            27 => Some(self.uint(8)?),
            31 => None,
            _ => return self.error("reserved additional information"),
        };
        let definite = |head: fn(u64) -> Head| match argument {
            Some(value) => Ok(head(value)),
            None => self.error("indefinite length not allowed here"),
        };
        Ok(match major {
            0 => definite(Head::Uint)?,
            1 => definite(Head::Negative)?,
            2 => Head::Bytes(argument),
            3 => Head::Text(argument),
            4 => Head::Array(argument),
            5 => Head::Map(argument),
            6 => definite(Head::Tag)?,
            _ => match (info, argument) {
                (20, _) => Head::Bool(false),
                (21, _) => Head::Bool(true),
                (22, _) => Head::Null,
                (23, _) => Head::Undefined,
                (25, Some(bits)) => Head::Float(f16_to_f64(bits as u16)),
                (26, Some(bits)) => Head::Float(f64::from(f32::from_bits(bits as u32))),
                (27, Some(bits)) => Head::Float(f64::from_bits(bits)),
                (31, None) => Head::Break,
                (_, Some(value)) => Head::Simple(value as u8),
                (_, None) => unreachable!("only info 31 has no argument"),
            },
        })
    }

    /// Reads the text of a text string whose head was read, `len` bytes long.
    pub fn text(&mut self, len: Option<u64>) -> Result<&'b str> {
        let Some(len) = len else {
            return self.error("indefinite text string");
        };
        let start = self.pos;
        let bytes = self.take_string(len)?;
        std::str::from_utf8(bytes).map_err(|_| Error {
            at: start,
            what: "invalid UTF-8",
        })
    }

    /// Reads a text string.
    pub fn str(&mut self) -> Result<&'b str> {
        match self.head()? {
            Head::Text(len) => self.text(len),
            _ => self.error("expected a text string"),
        }
    }

    /// Reads an unsigned integer.
    pub fn u64(&mut self) -> Result<u64> {
        match self.head()? {
            Head::Uint(value) => Ok(value),
            _ => self.error("expected an unsigned integer"),
        }
    }

    /// The depth of the items in an array, map or tag that is at `depth` itself, 0 for a
    /// message. An error if that is too deep.
    pub fn enter(&self, depth: usize) -> Result<usize> {
        if depth == MAX_DEPTH {
            return self.error("nested too deeply");
        }
        Ok(depth + 1)
    }

    /// Skips the next item, which is at `depth`, see [`Self::enter`].
    pub fn skip(&mut self, depth: usize) -> Result<()> {
        let mut items = match self.head()? {
            Head::Bytes(Some(len)) | Head::Text(Some(len)) => {
                self.take_string(len)?;
                return Ok(());
            }
            Head::Array(Some(len)) => Some(len),
            Head::Map(Some(len)) => Some(len.saturating_mul(2)),
            Head::Tag(_) => Some(1),
            Head::Bytes(None) | Head::Text(None) | Head::Array(None) | Head::Map(None) => None,
            Head::Break => return self.error("unexpected break"),
            _ => return Ok(()),
        };
        let depth = self.enter(depth)?;
        loop {
            match &mut items {
                Some(0) => return Ok(()),
                Some(left) => *left -= 1,
                None => {
                    if self.peek() == Some(0xff) {
                        self.pos += 1;
                        return Ok(());
                    }
                }
            }
            self.skip(depth)?;
        }
    }
}

/// The value of an IEEE 754 half precision float.
fn f16_to_f64(bits: u16) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from(bits >> 10 & 0x1f);
    let fraction = f64::from(bits & 0x3ff);
    sign * match exponent {
        0 => fraction * 2f64.powi(-24),
        31 if fraction == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        _ => (1.0 + fraction / 1024.0) * 2f64.powi(exponent - 15),
    }
}

/// The items of the CBOR sequence (RFC 8742) `bytes`, each as its bytes, e.g. the
/// messages of a frame. Ends after the first item that cannot be read, with its error.
#[cfg(test)]
pub fn items(bytes: &[u8]) -> impl Iterator<Item = Result<&[u8]>> {
    let mut reader = Reader::new(bytes);
    let mut failed = false;
    std::iter::from_fn(move || {
        if failed || reader.is_empty() {
            return None;
        }
        let start = reader.position();
        match reader.skip(0) {
            Ok(()) => Some(Ok(&bytes[start..reader.position()])),
            Err(error) => {
                // the rest cannot be told apart into items
                failed = true;
                Some(Err(error))
            }
        }
    })
}

#[cfg(test)]
mod tests;
