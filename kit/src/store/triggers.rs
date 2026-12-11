//! Triggers: a condition on what arrives in a store, and the time it first holds after a
//! start.
//!
//! A [`Trigger`] reads through [`Store`] only and keeps no clock: each [`Trigger::check`]
//! looks at what is newer than what it scanned before. Whoever waits for a trigger holds
//! the timeout and drops the trigger after a hit.

use std::collections::HashMap;

use super::logs::{LogLevel, PathLogs};
use super::numbers::{Labels, Number};
use super::query::{Datum, Every, Pick, Store, checked};

/// Which way a trace crosses a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// From below the level to at or above it.
    Rising,
    /// From above the level to at or below it.
    Falling,
}

/// A value a trace can hold.
#[derive(Clone, Debug, PartialEq)]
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
        match self {
            Self::Crosses { path, .. } | Self::Equals { path, .. } => {
                let newest = store.at(path, u64::MAX, Pick::AtOrBefore)?;
                Some(newest.time).filter(|&time| time >= since)
            }
            Self::Log { path, .. } => {
                let logs = store.logs(Some((since, u64::MAX)));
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
    /// For a crossing: the last number up to `scanned`, which a sample crosses from once
    /// the store dropped it.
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
            let logs = store.logs(Some((0, u64::MAX)));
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
            let logs = store.logs(Some((start, u64::MAX)));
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
        let Some(newest) = self.condition.newest(store, self.scanned) else {
            if let Condition::Crosses { path, .. } = &self.condition
                && self.before.is_none()
            {
                self.before = number_before(store, path, self.scanned, None);
            }
            return None;
        };
        let newest = newest.max(self.scanned);
        let after = self.scanned.saturating_add(1);
        let hit = match &self.condition {
            Condition::Crosses { path, level, edge } => {
                // a crossing at the start comes from the last number before it
                let mut before = number_before(store, path, self.scanned, self.before);
                let mut hit = None;
                // nulls and texts cross no level
                checked::scan(store, path, (after, newest), &mut |times, values| {
                    for (&time, &value) in times.iter().zip(values) {
                        if hit.is_some() || value.is_nan() {
                            continue;
                        }
                        if before.is_some_and(|before| match edge {
                            Edge::Rising => before < *level && value >= *level,
                            Edge::Falling => before > *level && value <= *level,
                        }) {
                            hit = Some(time);
                        }
                        before = Some(value);
                    }
                });
                if hit.is_none() {
                    self.before = before;
                }
                hit
            }
            Condition::Equals { path, state } => {
                // a trace that already holds the state at the start hits at the start
                let start = if self.scanned == self.from {
                    let held = store.at(path, self.from, Pick::AtOrBefore);
                    held.map_or(self.from, |held| held.time)
                } else {
                    after
                };
                let runs = checked::runs(store, path, (start, newest), 0, usize::MAX);
                let labels = store.labels(path);
                let hit = (runs.unwrap_or_default().runs.into_iter())
                    .find(|run| {
                        (run.value.as_ref()).is_some_and(|value| holds(value, state, labels))
                    })
                    .map(|run| run.start);
                hit.map(|hit| hit.max(self.from))
            }
            Condition::Log {
                pattern,
                path,
                min_level,
            } => {
                let logs = store.logs(Some((self.scanned, newest)));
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
}

/// The last number of the trace at `path` at or before `time`, else `dropped`, the one
/// kept from before, which the store may no longer hold.
fn number_before(store: &dyn Store, path: &str, time: u64, dropped: Option<f64>) -> Option<f64> {
    let number = |number: Number| Some(number.as_f64()).filter(|value| !value.is_nan());
    let held = store.at(path, time, Pick::AtOrBefore).and_then(|held| {
        number(held.value.number()).or_else(|| {
            // a null just before: the last number before it, read only then
            let m4 = checked::m4(store, path, (0, time), Every::All, 1)?;
            number(m4.last.first().copied().flatten()?.1)
        })
    });
    held.or(dropped)
}

/// Whether `value` is `state`: the same number, the same text, or a number whose label
/// in `labels` is the text.
fn holds(value: &Datum, state: &State, labels: Option<&Labels>) -> bool {
    match (value, state) {
        (Datum::Number(number), State::Number(state)) => number.as_f64() == *state,
        (Datum::Text(text), State::Text(state)) => **text == **state,
        (Datum::Number(number), State::Text(state)) => {
            labels.and_then(|labels| number.label(labels)) == Some(state.as_str())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
