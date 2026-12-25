//! Triggers: a condition on what arrives in a store, and the time it first holds after a
//! start.
//!
//! A [`Trigger`] reads through [`Store`] only and keeps no clock: each [`Trigger::check`]
//! looks at what arrived after what it scanned before. Whoever waits for a trigger holds
//! the timeout and drops the trigger after a hit.

use std::collections::HashMap;

use super::logs::{LogEntry, LogLevel};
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

/// How far the samples or log records of a path are looked at: all before `time` (ns) and
/// the first `seen` at it, as more of the same time may arrive after them; `usize::MAX` for
/// all at it.
#[derive(Clone, Copy, Debug)]
struct Scanned {
    time: u64,
    seen: usize,
}

impl Scanned {
    /// All of `entries` are looked at, `None` without one.
    fn all(entries: &[LogEntry]) -> Option<Self> {
        let time = entries.last()?.time;
        let before = entries.partition_point(|entry| entry.time < time);
        Some(Self {
            time,
            seen: entries.len() - before,
        })
    }
}

/// A [`Condition`] watched from a time on.
#[derive(Debug)]
pub struct Trigger {
    condition: Condition,
    from: u64,
    /// How far the trace is looked at, or where a log path that is not in `log_scanned`
    /// starts.
    scanned: Scanned,
    /// For a crossing: the last number looked at, which a sample crosses from once the
    /// store dropped it.
    before: Option<f64>,
    /// For a log condition: how far each log path is looked at.
    log_scanned: HashMap<String, Scanned>,
}

impl Trigger {
    /// A trigger on `condition` for what is at or after `from` nanoseconds. A trace that
    /// already holds the state of an `Equals` at `from` hits at `from`. A log path that is
    /// new after the first check starts at `from`.
    pub fn new(condition: Condition, from: u64) -> Self {
        Self {
            condition,
            from,
            scanned: Scanned {
                time: from,
                seen: usize::MAX,
            },
            before: None,
            log_scanned: HashMap::new(),
        }
    }

    /// A trigger on `condition` for what arrives after what `store` holds now, also at the
    /// same time. Each log path starts after its own newest record; a path that is new later
    /// starts at its beginning.
    pub fn after_now(condition: Condition, store: &dyn Store) -> Self {
        let newest = condition.newest(store, 0);
        let mut trigger = Self::new(condition, newest.unwrap_or(0));
        trigger.scanned = Scanned { time: 0, seen: 0 };
        match &trigger.condition {
            Condition::Log { .. } => {
                let logs = store.logs(None);
                for path in logs.paths() {
                    if let Some(all) = (logs.get(path)).and_then(|logs| Scanned::all(&logs.entries))
                    {
                        trigger.log_scanned.insert(path.to_owned(), all);
                    }
                }
            }
            Condition::Crosses { path, .. } | Condition::Equals { path, .. } => {
                if let Some(time) = newest {
                    let mut seen = 0;
                    checked::scan(store, path, (time, time), &mut |times, _| {
                        seen += times.len();
                    });
                    trigger.scanned = Scanned { time, seen };
                }
            }
        }
        trigger
    }

    /// The time (ns) of the first hit in what `store` got since the last check, `None`
    /// if there is none. Call it again after a miss when more may have arrived.
    pub fn check(&mut self, store: &dyn Store) -> Option<u64> {
        let scanned = self.scanned;
        match &self.condition {
            Condition::Log {
                pattern,
                path: watched,
                min_level,
            } => {
                // Each log path has its own clock: scan each one from its own position.
                let start =
                    (self.log_scanned.values()).fold(scanned.time, |t, path| t.min(path.time));
                let logs = store.logs(Some((start, u64::MAX)));
                let mut hit = None::<u64>;
                for path in logs.paths() {
                    let Some(path_logs) = logs.get(path) else {
                        continue;
                    };
                    if watched.as_ref().is_some_and(|watched| watched != path) {
                        continue;
                    }
                    let scanned = self.log_scanned.get(path).copied().unwrap_or(scanned);
                    let entries = path_logs.between(scanned.time, u64::MAX);
                    let at_scanned = entries.partition_point(|entry| entry.time == scanned.time);
                    let found = entries[at_scanned.min(scanned.seen)..]
                        .iter()
                        .find(|entry| {
                            min_level.is_none_or(|level| entry.level >= level)
                                && pattern.is_match(&entry.message)
                        })
                        .map(|entry| entry.time);
                    hit = hit.into_iter().chain(found).min();
                    if let Some(all) = Scanned::all(entries) {
                        self.log_scanned.insert(path.to_owned(), all);
                    }
                }
                hit
            }
            Condition::Crosses { path, level, edge } => {
                let start = (scanned.time).saturating_add(u64::from(scanned.seen == usize::MAX));
                // a crossing at the start comes from the last number before it
                self.before = (self.before).or_else(|| number_before(store, path, start));
                let newest = self.condition.newest(store, start)?;
                let mut before = self.before;
                let (mut skip, mut seen) = (scanned.seen, 0);
                let mut hit = None;
                // nulls and texts cross no level
                checked::scan(store, path, (start, newest), &mut |times, values| {
                    for (&time, &value) in times.iter().zip(values) {
                        seen += usize::from(time == newest);
                        let skipped = time == scanned.time && skip > 0;
                        skip -= usize::from(skipped);
                        if hit.is_some() || value.is_nan() {
                            continue;
                        }
                        if !skipped
                            && before.is_some_and(|before| match edge {
                                Edge::Rising => before < *level && value >= *level,
                                Edge::Falling => before > *level && value <= *level,
                            })
                        {
                            hit = Some(time);
                        }
                        before = Some(value);
                    }
                });
                if hit.is_none() {
                    self.before = before;
                    self.scanned = Scanned { time: newest, seen };
                }
                hit
            }
            Condition::Equals { path, state } => {
                let newest = self.condition.newest(store, scanned.time)?;
                // A trace that already holds the state at the start hits at the start. What
                // was looked at did not hold it, so it may be looked at again.
                let held = store.at(path, scanned.time, Pick::AtOrBefore);
                let start = held.map_or(scanned.time, |held| held.time);
                let runs = checked::runs(store, path, (start, newest), 0, usize::MAX);
                let labels = store.labels(path);
                let hit = (runs.unwrap_or_default().runs.into_iter())
                    .find(|run| {
                        (run.value.as_ref()).is_some_and(|value| holds(value, state, labels))
                    })
                    .map(|run| run.start.max(self.from));
                if hit.is_none() {
                    self.scanned.time = newest;
                }
                hit
            }
        }
    }
}

/// The last number of the trace at `path` before `time`.
fn number_before(store: &dyn Store, path: &str, time: u64) -> Option<f64> {
    let number = |number: Number| Some(number.as_f64()).filter(|value| !value.is_nan());
    let before = time.checked_sub(1)?;
    let held = store.at(path, before, Pick::AtOrBefore)?;
    number(held.value.number()).or_else(|| {
        // a null just before: the last number before it, read only then
        let m4 = checked::m4(store, path, (0, before), Every::All, 1)?;
        number(m4.last.first().copied().flatten()?.1)
    })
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
