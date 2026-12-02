//! Triggers: a condition on what arrives in a store, and the time it first holds after a
//! start.
//!
//! A [`Trigger`] reads through [`Store`] only and keeps no clock: each [`Trigger::check`]
//! looks at what is newer than what it scanned before. Whoever waits for a trigger holds
//! the timeout and drops the trigger after a hit.

use std::collections::HashMap;

use super::logs::{LogLevel, PathLogs};
use super::query::{Store, Window};
use super::sorted;
use super::traces::Samples;

/// Which way a trace crosses a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// From below the level to at or above it.
    Rising,
    /// From above the level to at or below it.
    Falling,
}

/// A value a trace can hold.
#[derive(Clone, Debug)]
pub enum State {
    /// A number; a bool is 0 or 1.
    Number(f64),
    /// A string, or the label of a number of the trace.
    Text(String),
}

/// What a [`Trigger`] waits for.
#[derive(Clone, Debug)]
pub enum Condition {
    /// The numeric trace at `path` (an element of an array too) crosses `level` in the
    /// direction of `edge`. Reaching the level counts.
    Crosses {
        path: String,
        level: f64,
        edge: Edge,
    },
    /// The trace at `path` holds `state`.
    Equals { path: String, state: State },
    /// A log record whose message matches `pattern`, of `path` and of at least
    /// `min_level` if given.
    Log {
        pattern: regex::Regex,
        path: Option<String>,
        min_level: Option<LogLevel>,
    },
}

impl Condition {
    /// The time (ns) of the newest data at or after `since` that the condition watches:
    /// of its trace, or of its log path, all log paths if it has none. A trigger starts
    /// from it, so that data of other paths ahead in time does not hide what arrives late
    /// at the watched path.
    pub fn newest(&self, store: &dyn Store, since: u64) -> Option<u64> {
        let window = Window::between(since, u64::MAX);
        match self {
            Self::Crosses { path, .. } | Self::Equals { path, .. } => {
                if let Some(series) = store.series(path, window).data {
                    series.timestamps.last().copied()
                } else {
                    store.trace(path, window).data?.timestamps.last().copied()
                }
            }
            Self::Log { path, .. } => {
                let logs = store.logs_in(window).data;
                match path {
                    Some(path) => logs.get(path)?.entries.last().map(|entry| entry.time),
                    None => logs.time_span().map(|(_, newest)| newest),
                }
            }
        }
    }
}

/// A [`Condition`] watched from a time on.
#[derive(Debug)]
pub struct Trigger {
    condition: Condition,
    from: u64,
    /// Everything up to this time (ns) is looked at.
    scanned: u64,
    /// The last value seen of a crossing trace.
    before: Option<f64>,
    /// For a log condition without a path: the time (ns) up to which each log path is
    /// looked at. A path not in it is looked at from `unseen_from`.
    log_scanned: HashMap<String, u64>,
    /// Where a log path that is not in `log_scanned` starts.
    unseen_from: u64,
}

impl Trigger {
    /// A trigger on `condition` for what is at or after `from` nanoseconds. A trace that
    /// already holds the state of an `Equals` at `from` hits at `from`. A log path of a
    /// condition without a path that is new after the first check starts at `from`.
    pub fn new(condition: Condition, from: u64) -> Self {
        Self {
            condition,
            from,
            scanned: from,
            before: None,
            log_scanned: HashMap::new(),
            unseen_from: from,
        }
    }

    /// A trigger on `condition` for what arrives after what `store` holds now. Each log
    /// path of a condition without a path starts at its own newest time; a log path that is new later starts at its beginning.
    pub fn after_now(condition: Condition, store: &dyn Store) -> Self {
        let from = condition.newest(store, 0).unwrap_or(0);
        let mut trigger = Self::new(condition, from);
        trigger.unseen_from = 0;
        if matches!(trigger.condition, Condition::Log { path: None, .. }) {
            let logs = store.logs_in(Window::between(0, u64::MAX)).data;
            for path in logs.paths() {
                if let Some(entry) = logs.get(path).and_then(|logs| logs.entries.last()) {
                    trigger.log_scanned.insert(path.to_owned(), entry.time);
                }
            }
        }
        trigger
    }

    /// The time (ns) of the first hit in what `store` got since the last check, `None`
    /// if there is none. Call it again after a miss when more may have arrived.
    pub fn check(&mut self, store: &dyn Store) -> Option<u64> {
        if let Condition::Log {
            pattern,
            path: None,
            min_level,
        } = &self.condition
        {
            // Each log path has its own clock: scan each one from its own position.
            let start = self
                .log_scanned
                .values()
                .copied()
                .fold(self.unseen_from, u64::min);
            let logs = store.logs_in(Window::between(start, u64::MAX)).data;
            let mut hit = None::<u64>;
            for path in logs.paths() {
                let Some(path_logs) = logs.get(path) else {
                    continue;
                };
                let scanned = self
                    .log_scanned
                    .get(path)
                    .copied()
                    .unwrap_or(self.unseen_from);
                let found = path_logs
                    .between(scanned.saturating_add(1), u64::MAX)
                    .iter()
                    .find(|entry| {
                        min_level.is_none_or(|level| entry.level >= level)
                            && pattern.is_match(&entry.message)
                    })
                    .map(|entry| entry.time);
                hit = hit.into_iter().chain(found).min();
                if let Some(last) = path_logs.entries.last() {
                    let seen = self.log_scanned.entry(path.to_owned()).or_insert(scanned);
                    *seen = (*seen).max(last.time);
                }
            }
            return hit;
        }
        let newest = self
            .condition
            .newest(store, self.scanned)?
            .max(self.scanned);
        let window = Window::between(self.scanned, newest);
        let hit = match &self.condition {
            Condition::Crosses { path, level, edge } => {
                let series = store.series(path, window).data?;
                self.before = self
                    .before
                    .or_else(|| series.index_at(self.scanned).map(|i| series.value(i)))
                    .filter(|value| !value.is_nan());
                let mut hit = None;
                for index in series.within((self.scanned.saturating_add(1), u64::MAX)) {
                    let value = series.value(index);
                    if value.is_nan() {
                        continue;
                    }
                    let crossed = self.before.is_some_and(|before| match edge {
                        Edge::Rising => before < *level && value >= *level,
                        Edge::Falling => before > *level && value <= *level,
                    });
                    if crossed {
                        hit = Some(series.timestamps[index]);
                        break;
                    }
                    self.before = Some(value);
                }
                hit
            }
            Condition::Equals { path, state } => self.equals(store, window, path, state),
            Condition::Log {
                pattern,
                path,
                min_level,
            } => {
                let logs = store.logs_in(window).data;
                let after = self.scanned.saturating_add(1);
                let first = |logs: &PathLogs| {
                    logs.between(after, u64::MAX)
                        .iter()
                        .find(|entry| {
                            min_level.is_none_or(|level| entry.level >= level)
                                && pattern.is_match(&entry.message)
                        })
                        .map(|entry| entry.time)
                };
                path.as_ref()
                    .and_then(|path| logs.get(path))
                    .and_then(first)
            }
        };
        if hit.is_none() {
            self.scanned = newest;
        }
        hit
    }

    fn equals(&self, store: &dyn Store, window: Window, path: &str, state: &State) -> Option<u64> {
        let (timestamps, holds): (&[u64], Box<dyn Fn(usize) -> bool + '_>) =
            if let Some(series) = store.series(path, window).data {
                let labels = store.labels(path);
                let holds = move |index: usize| match state {
                    State::Number(number) => series.value(index) == *number,
                    State::Text(text) => labels
                        .and_then(|labels| series.number(index).label(labels))
                        .is_some_and(|label| label == text),
                };
                (series.timestamps, Box::new(holds))
            } else {
                let trace = store.trace(path, window).data?;
                let (Samples::Strings(strings), State::Text(text)) = (trace.samples, state) else {
                    return None;
                };
                let holds = move |index: usize| strings.get(index) == Some(text.as_str());
                (trace.timestamps, Box::new(holds))
            };
        if self.scanned == self.from
            && let Some(index) = sorted::index_at(timestamps, self.from)
            && holds(index)
        {
            return Some(self.from);
        }
        sorted::within(timestamps, (self.scanned.saturating_add(1), u64::MAX))
            .find(|&index| holds(index))
            .map(|index| timestamps[index])
    }
}

#[cfg(test)]
mod tests;
