use super::Version;
use super::growing::{Count, share};
use super::sorted::{between_by, lower_bound_by, upper_bound_by};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The path of the records without one, which are of the target as a whole.
pub const DEFAULT_PATH: &str = "log/default";

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize, serde::Serialize,
)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[allow(dead_code)]
impl LogLevel {
    pub fn as_index(&self) -> usize {
        match self {
            LogLevel::Trace => 0,
            LogLevel::Debug => 1,
            LogLevel::Info => 2,
            LogLevel::Warn => 3,
            LogLevel::Error => 4,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }

    pub const ALL: [LogLevel; 5] = [
        LogLevel::Trace,
        LogLevel::Debug,
        LogLevel::Info,
        LogLevel::Warn,
        LogLevel::Error,
    ];
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    /// Nanoseconds in the time domain of the target.
    pub time: u64,
    pub level: LogLevel,
    pub message: String,
}

impl LogEntry {
    /// A record without its path, which [`Logs`] keeps it under. A record without a
    /// timestamp gets `now`, the newest time of the received data, or the wall-clock
    /// time if there is none.
    pub fn new(timestamp: u64, level: u8, message: &str, now: Option<u64>) -> Self {
        use proto::level;
        let level = match level {
            level::TRACE => LogLevel::Trace,
            level::DEBUG => LogLevel::Debug,
            level::INFO => LogLevel::Info,
            level::WARN => LogLevel::Warn,
            // more severe levels, e.g. fatal
            _ => LogLevel::Error,
        };

        let time = if timestamp > 0 {
            timestamp
        } else {
            now.unwrap_or_else(|| {
                chrono::Utc::now()
                    .timestamp_nanos_opt()
                    .map_or(0, |nanos| nanos as u64)
            })
        };

        Self {
            time,
            level,
            message: message.to_owned(),
        }
    }
}

/// The log records of one path, in the order of their times.
#[derive(Default)]
pub struct PathLogs {
    pub entries: Vec<LogEntry>,
    /// The capacity of all messages of `entries`.
    message_bytes: u64,
    /// Changes when an entry is put before others rather than appended, so views that
    /// keep what they made of the entries make it anew.
    order: Version,
}

impl PathLogs {
    /// Changes when an entry is put before others rather than appended.
    pub fn order(&self) -> Version {
        self.order
    }

    /// The entries from `start` up to `end` nanoseconds, without `end`.
    pub fn between(&self, start: u64, end: u64) -> &[LogEntry] {
        &self.entries[between_by(&self.entries, (start, end), |entry| entry.time)]
    }
}

/// The log records received, by their paths, so that a view reads only the records of
/// the paths it shows.
#[derive(Default)]
pub struct Logs {
    by_path: BTreeMap<Arc<str>, PathLogs>,
    /// Times of the first and the newest entry of all paths.
    span: Option<(u64, u64)>,
}

/// The path a record is kept under: [`DEFAULT_PATH`] if it has none.
fn key(path: &str) -> &str {
    if path.is_empty() { DEFAULT_PATH } else { path }
}

impl Logs {
    /// Adds `entry` at `path`, [`DEFAULT_PATH`] if it is empty, in the order of the
    /// times, after the entries of the same time, e.g. also when another outpost sends
    /// it late. Returns whether its path is new.
    pub fn push(&mut self, path: &str, entry: LogEntry) -> bool {
        let path = key(path);
        self.span = Some(match self.span {
            Some((first, newest)) => (first.min(entry.time), newest.max(entry.time)),
            None => (entry.time, entry.time),
        });
        // the path is allocated once, not for each record
        let new_path = !self.by_path.contains_key(path);
        if new_path {
            self.by_path.insert(path.into(), PathLogs::default());
        }
        let Some(logs) = self.by_path.get_mut(path) else {
            unreachable!("the path was just added");
        };
        let at = upper_bound_by(&logs.entries, entry.time, |known| known.time);
        if at < logs.entries.len() {
            logs.order = Version::default();
        }
        logs.message_bytes += entry.message.capacity() as u64;
        logs.entries.insert(at, entry);
        new_path
    }

    /// Drops the records older than `t`, keeping the paths.
    pub(crate) fn drop_before(&mut self, t: u64) {
        for logs in self.by_path.values_mut() {
            let dropped = lower_bound_by(&logs.entries, t, |entry| entry.time);
            if dropped == 0 {
                continue;
            }
            for entry in logs.entries.drain(..dropped) {
                logs.message_bytes -= entry.message.capacity() as u64;
            }
            logs.order = Version::default();
        }
        self.span = (self.by_path.values())
            .filter_map(|logs| Some((logs.entries.first()?.time, logs.entries.last()?.time)))
            .reduce(|(first, last), (other_first, other_last)| {
                (first.min(other_first), last.max(other_last))
            });
    }

    /// Gives back the capacity of the entries beyond twice their number, e.g. after
    /// [`Self::drop_before`], which keeps it.
    pub(crate) fn compact(&mut self) {
        for logs in self.by_path.values_mut() {
            let len = logs.entries.len();
            if logs.entries.capacity() > 2 * len {
                logs.entries.shrink_to(2 * len);
            }
        }
    }

    /// What the records count, with those older than `cut` dropped and the entries
    /// compacted after it, their messages in proportion to those left.
    pub(crate) fn count(&self, cut: Option<u64>) -> Count {
        let (mut bytes, mut compacted) = (0, 0);
        for logs in self.by_path.values() {
            let len = logs.entries.len();
            let dropped = cut.map_or(0, |t| lower_bound_by(&logs.entries, t, |e| e.time));
            let capacity = logs.entries.capacity();
            let messages = share(logs.message_bytes, len - dropped, len);
            let entries = |capacity: usize| (capacity * size_of::<LogEntry>()) as u64 + messages;
            let smaller = capacity.min(2 * (len - dropped));
            bytes += entries(if cut.is_some() { smaller } else { capacity });
            compacted += entries(smaller);
        }
        Count {
            heap: bytes,
            committed: bytes,
            next: bytes,
            compacted,
            ..Count::NONE
        }
    }

    /// The bytes that adding a record with a message of `message_len` bytes at `path`
    /// needs while it is added, and the bytes it adds. They differ when the entries
    /// move to a larger buffer, which holds the old and the new one at once. With `cut`
    /// the entries are those after the data older than it was dropped and compacted.
    pub(crate) fn growth(&self, path: &str, message_len: usize, cut: Option<u64>) -> (u64, u64) {
        let (len, capacity) = (self.by_path.get(key(path))).map_or((0, 0), |logs| {
            let len = logs.entries.len();
            match cut {
                None => (len, logs.entries.capacity()),
                Some(t) => {
                    let kept = len - lower_bound_by(&logs.entries, t, |e| e.time);
                    (kept, kept)
                }
            }
        });
        let bytes = |entries: usize| (entries * size_of::<LogEntry>() + message_len) as u64;
        if len < capacity {
            return (bytes(0), bytes(0));
        }
        let grown = (capacity * 2).max(4);
        (bytes(grown), bytes(grown - capacity))
    }

    /// Moves all entries to `time`, keeping their order.
    pub fn move_all_to(&mut self, time: u64) {
        for logs in self.by_path.values_mut() {
            for entry in &mut logs.entries {
                entry.time = time;
            }
            logs.order = Version::default();
        }
        self.span = self.span.map(|_| (time, time));
    }

    /// The records of all paths, those of each path in the order of their times.
    pub fn entries(&self) -> impl Iterator<Item = &LogEntry> {
        self.by_path.values().flat_map(|logs| &logs.entries)
    }

    /// The records at `path`, if any arrived.
    pub fn get(&self, path: &str) -> Option<&PathLogs> {
        self.by_path.get(path)
    }

    /// The path and the records at `path`, if any arrived.
    pub fn get_key_value(&self, path: &str) -> Option<(&Arc<str>, &PathLogs)> {
        self.by_path.get_key_value(path)
    }

    /// Whether records at `path` arrived.
    pub fn has_path(&self, path: &str) -> bool {
        self.by_path.contains_key(path)
    }

    /// The paths of the entries, in order.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.by_path.keys().map(|path| &**path)
    }

    /// The records of all paths from `start` up to `end` nanoseconds, without `end`, a
    /// slice in the order of the times for each path.
    pub fn between(&self, start: u64, end: u64) -> impl Iterator<Item = &[LogEntry]> {
        (self.by_path.values())
            .map(move |logs| logs.between(start, end))
            .filter(|entries| !entries.is_empty())
    }

    /// The first of the most severe records of all paths from `start` up to `end`
    /// nanoseconds, without `end`.
    pub fn most_severe_between(&self, start: u64, end: u64) -> Option<&LogEntry> {
        (self.between(start, end).flatten())
            .min_by_key(|entry| (std::cmp::Reverse(entry.level), entry.time))
    }

    /// The first `count` records of all paths from `start` up to `end` nanoseconds,
    /// without `end`, in the order of their times, and how many there are in all.
    pub fn first_between(&self, start: u64, end: u64, count: usize) -> (Vec<&LogEntry>, usize) {
        let mut all = 0;
        // the first ones of all paths are among the first ones of each
        let mut first = Vec::new();
        for entries in self.between(start, end) {
            all += entries.len();
            first.extend(entries.iter().take(count));
        }
        // stable, so that records of the same time keep the order of their paths
        first.sort_by_key(|entry| entry.time);
        first.truncate(count);
        (first, all)
    }

    /// Times of the first and the newest entry of all paths.
    pub fn time_span(&self) -> Option<(u64, u64)> {
        self.span
    }
}

#[cfg(test)]
mod tests;
