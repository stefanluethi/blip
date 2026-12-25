//! The received messages, to save them to a file and load them again.
//!
//! A recording file is a CBOR sequence (RFC 8742): a `Header` followed by the
//! messages, each the CBOR item of a WebSocket frame, compressed with gzip. Uncompressed
//! files and files of several gzip members, e.g. appended to by the outpost, are read as
//! well.
//!
//! Since version 2, a text string between the messages names the connection the
//! messages after it were received from, the source. Messages before the first name
//! have no source, as all messages of version 1, which are those of one connection.
//!
//! Version 3 has the layout of version 2: it only adds messages (blocks of samples and
//! the Hello).
//!
//! While recording, the messages are compressed as they arrive, a gzip member for
//! each `CHUNK` bytes of them, so a recording takes a fraction of the memory of the
//! messages. The chunks are small, so compressing one takes a fraction of a frame and
//! the view does not stutter. Saving writes the members one after another, as they
//! are, which is the file.

use super::Level;
use super::ingest::{Ingest, Input};
use super::protocol::Parser;
use super::said::{Said, malformed_block};
use super::session::notify;
use flate2::{Compression, read::MultiGzDecoder, write::GzEncoder};
use std::io::{Cursor, Read, Write};

/// The value of [`Header::format`].
const FORMAT: &str = "blip recording";
/// Version of the format written by [`Recorder::to_file`].
const VERSION: u32 = 3;
/// Bytes of messages compressed together into a gzip member while recording, at most
/// about 1 ms of compressing.
const CHUNK: usize = 1 << 16;
/// The level the members are compressed at. Measured with values in 64 KiB chunks,
/// level 2 compresses as fast as level 1 into files 12% smaller, 2% larger than gzip's
/// default level 6, which takes 3.5 times as long.
const LEVEL: u32 = 2;

/// The first item of a recording file.
#[derive(serde::Deserialize, serde::Serialize)]
struct Header {
    /// Always [`FORMAT`], to tell a recording from other CBOR.
    format: String,
    version: u32,
}

/// The messages received since the data was last cleared, or those of an opened file.
///
/// It also keeps the latest descriptions of the targets, with which a new recording
/// starts, whether it records or not.
#[derive(Debug)]
pub struct Recorder {
    /// The gzip members of the [`CHUNK`]s compressed so far, the first one starting
    /// with the [`Header`], each in a buffer of its own, so adding one never copies
    /// those before.
    members: Vec<Vec<u8>>,
    /// The messages since the last member, one after another, and the names of their
    /// sources where it changes; the header before the first member.
    pending: Vec<u8>,
    len: usize,
    /// The source of the last message.
    source: String,
    /// The latest descriptions of the targets, with which a new recording starts.
    descriptions: Descriptions,
    /// The file this was opened from, as it was opened, until the recording restarts.
    opened: Option<Vec<u8>>,
}

/// What a target describes itself with, which it sends only once or seldom.
#[derive(Debug)]
enum Described {
    Hello(proto::Hello),
    Actions(Vec<proto::ActionDescriptor>),
    Metadata(proto::TraceMetadata),
}

/// The latest `Hello` and actions of each source and the latest metadata of each source
/// and path, in the order they first arrived.
#[derive(Default, Debug)]
pub(crate) struct Descriptions(Vec<(String, Described)>);

impl Descriptions {
    /// Keeps `said` from `source` as the latest of its kind, if it describes.
    pub(crate) fn keep(&mut self, source: &str, said: &Said<'_>) {
        use Input::{Actions, Metadata};
        if !matches!(said, Said::Hello(_) | Said::Input(Actions(_) | Metadata(_))) {
            return;
        }
        let known = self.0.iter_mut().find(|(name, described)| {
            name == source
                && match (described, said) {
                    (Described::Hello(_), Said::Hello(_)) => true,
                    (Described::Actions(_), Said::Input(Actions(_))) => true,
                    (Described::Metadata(known), Said::Input(Metadata(new))) => {
                        known.path == new.path
                    }
                    _ => false,
                }
        });
        match (known, said) {
            (Some((_, Described::Hello(known))), Said::Hello(new)) => known.clone_from(new),
            (Some((_, Described::Actions(known))), Said::Input(Actions(new))) => {
                known.clear();
                known.extend_from_slice(new);
            }
            (Some((_, Described::Metadata(known))), Said::Input(Metadata(new))) => {
                known.clone_from(new)
            }
            (Some(_), _) => {}
            (None, Said::Hello(new)) => self.add(source, Described::Hello((*new).clone())),
            (None, Said::Input(Actions(new))) => self.add(source, Described::Actions(new.to_vec())),
            (None, Said::Input(Metadata(new))) => {
                self.add(source, Described::Metadata((*new).clone()))
            }
            (None, _) => {}
        }
    }

    fn add(&mut self, source: &str, described: Described) {
        self.0.push((source.to_owned(), described));
    }
}

impl Default for Recorder {
    fn default() -> Self {
        let header = Header {
            format: FORMAT.to_owned(),
            version: VERSION,
        };
        Self {
            members: vec![],
            pending: serde_cbor_2::to_vec(&header).expect("writing to memory"),
            len: 0,
            source: String::new(),
            descriptions: Descriptions::default(),
            opened: None,
        }
    }
}

/// `bytes` as one gzip member.
fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::new(LEVEL));
    encoder
        .write_all(bytes)
        .and_then(|()| encoder.finish())
        .expect("writing to memory does not fail")
}

/// What [`read_file`] found in a recording file.
#[derive(Debug, PartialEq)]
pub struct Loaded {
    pub messages: usize,
    /// Why the file could not be read to its end, e.g. as it was cut off.
    pub problem: Option<String>,
    /// What went wrong reading the messages, e.g. a malformed block, without repeats.
    pub notices: Vec<(Level, String)>,
}

impl Recorder {
    /// Records `frame`, the bytes of a message received from `source`, as they are.
    pub(crate) fn push(&mut self, source: &str, frame: &[u8]) {
        self.name(source);
        self.pending.extend_from_slice(frame);
        self.written();
    }

    /// Records `said` from `source`, if `recording`: its `bytes` as they arrived, or the
    /// message of what arrived typed.
    pub(crate) fn record(
        &mut self,
        source: &str,
        said: &Said<'_>,
        bytes: Option<&[u8]>,
        recording: bool,
    ) {
        if recording && self.opened.is_some() {
            self.restart();
        }
        self.descriptions.keep(source, said);
        if recording {
            self.write(source, said, bytes);
        }
    }

    /// Records `said` from `source`: its `bytes`, or without them its message written
    /// with serde. A text string is not recorded, as it would name a source, nor the
    /// latest value of a sample, which is no message.
    fn write(&mut self, source: &str, said: &Said<'_>, bytes: Option<&[u8]>) {
        match bytes {
            Some(bytes) if bytes.first().is_none_or(|head| head >> 5 == 3) => {
                log::warn!("dropped a text item of {source} from the recording");
            }
            Some(bytes) => self.push(source, bytes),
            None => {
                if let Some(message) = said.message() {
                    self.name(source);
                    serde_cbor_2::to_writer(&mut self.pending, &message)
                        .expect("writing to memory");
                    self.written();
                }
            }
        }
    }

    /// Starts a new recording, which begins with the latest descriptions, written as
    /// typed messages, and drops the opened file.
    pub(crate) fn restart(&mut self) {
        let descriptions = std::mem::take(&mut self.descriptions);
        *self = Self::default();
        for (source, described) in &descriptions.0 {
            let said = match described {
                Described::Hello(hello) => Said::Hello(hello),
                Described::Actions(actions) => Said::Input(Input::Actions(actions)),
                Described::Metadata(metadata) => Said::Input(Input::Metadata(metadata)),
            };
            self.write(source, &said, None);
        }
        self.descriptions = descriptions;
    }

    /// Leaves the Hello of `source` out of the recordings to come, with its clock.
    pub(crate) fn forget_hello(&mut self, source: &str) {
        (self.descriptions.0).retain(|(name, described)| {
            name != source || !matches!(described, Described::Hello(_))
        });
    }

    /// The recording of the file `file` as it was opened, with the `messages` read from
    /// it and the `descriptions` in it.
    pub(crate) fn opened(file: Vec<u8>, messages: usize, descriptions: Descriptions) -> Self {
        Self {
            len: messages,
            descriptions,
            opened: Some(file),
            ..Self::default()
        }
    }

    /// Writes the name of `source` if it is not that of the last message.
    fn name(&mut self, source: &str) {
        if source != self.source {
            serde_cbor_2::to_writer(&mut self.pending, &source).expect("writing to memory");
            source.clone_into(&mut self.source);
        }
    }

    /// Counts the message written to the pending bytes and compresses them at a chunk.
    fn written(&mut self) {
        self.len += 1;
        if self.pending.len() >= CHUNK {
            self.members.push(compress(&self.pending));
            self.pending.clear();
        }
    }

    /// The number of recorded messages.
    pub fn messages(&self) -> usize {
        self.len
    }

    /// The contents of a recording file of the messages: the members compressed while
    /// recording and the messages since, compressed as one more. A file that was
    /// opened and not recorded on since is returned as it was opened.
    pub fn to_file(&self) -> Vec<u8> {
        if let Some(file) = &self.opened {
            return file.clone();
        }
        let mut file = self.members.concat();
        if !self.pending.is_empty() {
            file.extend(compress(&self.pending));
        }
        file
    }
}

/// Whether `file` starts like a recording file rather than a layout.
pub fn is_recording(file: &[u8]) -> bool {
    let gzip = file.starts_with(&[0x1f, 0x8b]);
    gzip || read_header(file).is_some()
}

/// The header at the start of `bytes` if its format is [`FORMAT`], and its length in
/// bytes.
fn read_header(bytes: &[u8]) -> Option<(Header, usize)> {
    let mut items = serde_cbor_2::Deserializer::from_slice(bytes).into_iter::<Header>();
    let header = items
        .next()?
        .ok()
        .filter(|header| header.format == FORMAT)?;
    Some((header, items.byte_offset()))
}

/// Bytes decompressed at once while reading a file, about 0.2 ms of inflating.
const READ_CHUNK: usize = 1 << 16;
/// Messages read between looks at the clock, a fraction of a millisecond of them.
const MESSAGES_PER_LOOK: usize = 256;
/// The most bytes a message can take, far more than any target sends. A longer one
/// is damaged, e.g. its length, rather than waiting for the rest of the file.
const MAX_MESSAGE: usize = 64 << 20;

/// The bytes of a recording file as they are read: decompressed or as they are.
enum Source {
    Gzip(MultiGzDecoder<Cursor<Vec<u8>>>),
    Plain(Cursor<Vec<u8>>),
}

impl Source {
    /// The bytes of the file read so far.
    fn position(&self) -> u64 {
        match self {
            Source::Gzip(decoder) => decoder.get_ref().position(),
            Source::Plain(cursor) => cursor.position(),
        }
    }

    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Source::Gzip(decoder) => decoder.read(buffer),
            Source::Plain(cursor) => cursor.read(buffer),
        }
    }
}

/// Reads a recording file a part at a time, so that a long one is read across frames
/// and the view stays responsive, decompressing only the part being read.
pub struct FileReader {
    source: Source,
    len: usize,
    /// The decompressed bytes from the item being read on.
    buffer: Vec<u8>,
    /// Whether all bytes are decompressed, or as many as could be.
    ended: bool,
    /// Whether all messages are read.
    done: bool,
    /// The source of the messages being read.
    name: String,
    messages: usize,
    problem: Option<String>,
    /// What reads the messages.
    parser: Parser,
    /// The latest descriptions read.
    descriptions: Descriptions,
    notices: Vec<(Level, String)>,
}

impl FileReader {
    /// Starts reading the recording `file`, after its header, or tells why it is none.
    pub fn new(file: Vec<u8>) -> Result<Self, String> {
        let len = file.len();
        let source = if file.starts_with(&[0x1f, 0x8b]) {
            Source::Gzip(MultiGzDecoder::new(Cursor::new(file)))
        } else {
            Source::Plain(Cursor::new(file))
        };
        let mut reader = Self {
            source,
            len,
            buffer: vec![],
            ended: false,
            done: false,
            name: String::new(),
            messages: 0,
            problem: None,
            parser: Parser::default(),
            descriptions: Descriptions::default(),
            notices: vec![],
        };
        // the header is a few bytes at the start
        reader.fill(READ_CHUNK);
        let Some((header, len)) = read_header(&reader.buffer) else {
            return Err("the file is not a blip recording".to_owned());
        };
        if header.version > VERSION {
            return Err(format!(
                "the recording has version {}, this blip reads up to version {VERSION}",
                header.version
            ));
        }
        reader.buffer.drain(..len);
        Ok(reader)
    }

    /// Decompresses bytes until the buffer holds `wanted` or all are.
    fn fill(&mut self, wanted: usize) {
        while !self.ended && self.buffer.len() < wanted {
            let start = self.buffer.len();
            self.buffer.resize(start + READ_CHUNK, 0);
            let read = self.source.read(&mut self.buffer[start..]);
            self.buffer.truncate(start + *read.as_ref().unwrap_or(&0));
            match read {
                Ok(0) => self.ended = true,
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) => {
                    // the bytes read so far are kept
                    self.problem = Some(format!("the file is cut off or damaged: {error}"));
                    self.ended = true;
                }
            }
        }
    }

    /// Reads the messages of the file into `store` in the order they were received,
    /// while `more` tells there is time for more, which it is asked every few
    /// messages. Answers to invocations are dropped, messages that cannot be read are
    /// logged. Returns whether all are read.
    pub fn read(&mut self, more: impl FnMut() -> bool, store: &mut dyn Ingest) -> bool {
        let mut parser = std::mem::take(&mut self.parser);
        let mut descriptions = std::mem::take(&mut self.descriptions);
        let mut notices = std::mem::take(&mut self.notices);
        let done = self.read_raw(more, |source, item| {
            parser.item(item, true, |said, _| {
                descriptions.keep(source, &said);
                if let Said::Unreadable { name, error } = said {
                    log::warn!("error reading a message of {source}: {error}");
                    if name == Some("Samples") {
                        notify(&mut notices, Level::Error, malformed_block(source));
                    }
                }
                if let Some(input) = said.input() {
                    store.ingest(source, input);
                }
            });
        });
        self.parser = parser;
        self.descriptions = descriptions;
        self.notices = notices;
        done
    }

    /// Calls `receive` with the source and each item of the file, as it is in the
    /// file, in the order they were received, while `more` tells there is time for
    /// more. Returns whether all are read.
    pub(crate) fn read_raw(
        &mut self,
        mut more: impl FnMut() -> bool,
        mut receive: impl FnMut(&str, &[u8]),
    ) -> bool {
        while !self.done {
            let mut reader = super::cbor::Reader::new(&self.buffer);
            // the bytes of the items read
            let mut consumed = 0;
            let mut read = 0;
            let mut out_of_time = false;
            while !reader.is_empty() {
                if let Err(error) = reader.skip(0) {
                    // the item may go on in the bytes not decompressed yet
                    let partial = self.buffer.len() - consumed;
                    if !error.is_end() || self.ended || partial > MAX_MESSAGE {
                        self.problem
                            .get_or_insert_with(|| format!("a message cannot be read: {error}"));
                        self.done = true;
                    }
                    break;
                }
                let item = &self.buffer[consumed..reader.position()];
                consumed = reader.position();
                // messages are maps, a text string names the source
                if let Ok(name) = super::cbor::Reader::new(item).str() {
                    name.clone_into(&mut self.name);
                } else {
                    receive(&self.name, item);
                    self.messages += 1;
                    read += 1;
                    if read % MESSAGES_PER_LOOK == 0 && !more() {
                        out_of_time = true;
                        break;
                    }
                }
            }
            self.buffer.drain(..consumed);
            if self.ended && self.buffer.is_empty() {
                self.done = true;
            }
            if self.done || out_of_time {
                break;
            }
            // more than a chunk, and twice the bytes of a long item, so that one is
            // read again only so often, but little more than the longest message
            let wanted = (self.buffer.len() + READ_CHUNK)
                .max(2 * self.buffer.len())
                .min(MAX_MESSAGE + READ_CHUNK);
            self.fill(wanted);
            if !more() {
                break;
            }
        }
        self.done
    }

    /// How much of the file is read, from 0 to 1.
    pub fn progress(&self) -> f32 {
        if self.done || self.len == 0 {
            1.0
        } else {
            self.source.position() as f32 / self.len as f32
        }
    }

    /// What was found in the file, all of it once [`Self::read`] returned true.
    pub fn loaded(&self) -> Loaded {
        Loaded {
            messages: self.messages,
            problem: self.problem.clone(),
            notices: self.notices.clone(),
        }
    }

    /// The recording of the file as it was opened, which saves it again as it is, and
    /// what was found in it.
    pub fn finish(self) -> (Recorder, Loaded) {
        let loaded = self.loaded();
        let file = match self.source {
            Source::Gzip(decoder) => decoder.into_inner().into_inner(),
            Source::Plain(cursor) => cursor.into_inner(),
        };
        (
            Recorder::opened(file, self.messages, self.descriptions),
            loaded,
        )
    }
}

/// Calls `receive` with the source and each frame of the recording `file` in the order
/// they were received, all at once.
#[cfg(any(test, feature = "test-util"))]
pub fn read_file(file: &[u8], mut receive: impl FnMut(&str, &[u8])) -> Result<Loaded, String> {
    let mut reader = FileReader::new(file.to_vec())?;
    while !reader.read_raw(|| true, &mut receive) {}
    Ok(reader.loaded())
}

#[cfg(test)]
mod tests;
