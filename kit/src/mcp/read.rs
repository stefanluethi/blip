//! The tools that read the store: `list`, `read_trace` and `read_logs`, with the limits
//! of their answers and the conversion of times.

use crate::store::actions::Announced;
use crate::store::logs::{LogEntry, LogLevel};
use crate::store::numbers::{Labels, Number, NumberKind};
use crate::store::time_base::{seconds_since, timestamp_at};
use crate::store::traces::{Samples, Series, Trace};
use crate::store::{Store, Window};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::ops::{Range, RangeInclusive};

/// The refusal of a read while nothing is kept, and the note of `list`.
pub(super) const NOT_RECORDED: &str = "Nothing is recorded: call `record` with `on: true` first, \
    so that the samples that arrive are kept. Then read again.";

#[derive(Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Traces,
    Logs,
    Actions,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl From<Level> for LogLevel {
    fn from(level: Level) -> Self {
        match level {
            Level::Trace => Self::Trace,
            Level::Debug => Self::Debug,
            Level::Info => Self::Info,
            Level::Warn => Self::Warn,
            Level::Error => Self::Error,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct List {
    /// Only this kind of entry, else traces, logs and actions.
    kind: Option<Kind>,
    /// Only entries whose path starts with this.
    prefix: Option<String>,
    /// How many entries at most, 100 by default, 1 to 500.
    limit: Option<usize>,
    /// The `next_cursor` of the answer before, to read on.
    cursor: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReadTrace {
    /// The path of the trace, of an element of an array e.g. `imu.acc[0]`.
    path: String,
    /// Seconds since the origin to read from, the start by default.
    from: Option<f64>,
    /// Seconds since the origin to read to, inclusive, the end by default.
    to: Option<f64>,
    /// How many points or changes at most, 100 by default, 4 to 1000.
    max_points: Option<usize>,
    /// Instead of a range, the value current at this time in seconds since the origin.
    at: Option<f64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReadLogs {
    /// Seconds since the origin to read from, the start by default.
    from: Option<f64>,
    /// Seconds since the origin to read to, inclusive, the end by default.
    to: Option<f64>,
    /// Only the records of these paths, else of all.
    paths: Option<Vec<String>>,
    /// Only records of this level or more severe.
    min_level: Option<Level>,
    /// Only records whose message matches this regular expression, which is case
    /// sensitive unless it starts with `(?i)`.
    pattern: Option<String>,
    /// How many records at most, 50 by default, 1 to 500.
    limit: Option<usize>,
    /// The `next_cursor` of the answer before, to read on.
    cursor: Option<String>,
}

/// `asked` or `default` taken into `bounds`; a value moved to a bound adds a note.
pub(super) fn limit<T: Copy + PartialOrd + std::fmt::Display>(
    name: &str,
    asked: Option<T>,
    default: T,
    bounds: RangeInclusive<T>,
    notes: &mut Vec<String>,
) -> T {
    let Some(asked) = asked else { return default };
    let (bound, moved) = if asked < *bounds.start() {
        (*bounds.start(), "raised")
    } else if asked > *bounds.end() {
        (*bounds.end(), "cut")
    } else {
        return asked;
    };
    notes.push(format!("{name} {asked} {moved} to {bound}"));
    bound
}

/// `answer` with the `notes` if there are any.
pub(super) fn with_notes(mut answer: Value, notes: Vec<String>) -> Value {
    if !notes.is_empty() {
        answer["notes"] = json!(notes);
    }
    answer
}

/// What `list` gives one entry of.
enum Entry<'a> {
    Trace(Trace<'a>),
    Log(&'a str, usize),
    Action(&'a Announced),
}

/// The number of entries given before, from the `next_cursor` of an earlier answer.
fn cursor(text: Option<&str>) -> Result<usize, String> {
    text.map_or(Ok(0), |text| {
        text.parse()
            .map_err(|_| format!("Bad cursor {text}: give the `next_cursor` of an earlier answer."))
    })
}

/// The traces, the logs and the actions, in this order, a page of them from `cursor`.
pub(super) fn list(store: &dyn Store, args: List, waiting: bool) -> Result<Value, String> {
    let mut notes = vec![];
    if waiting {
        notes.push(NOT_RECORDED.to_owned());
    }
    let limit = limit("limit", args.limit, 100, 1..=500, &mut notes);
    let cursor = cursor(args.cursor.as_deref())?;
    let prefix = args.prefix.as_deref().unwrap_or_default();
    let wants = |kind| args.kind.is_none_or(|asked| asked == kind);
    let logs = store.logs_in(Window::NONE).data;
    let actions = store.announced_actions();
    let traces = wants(Kind::Traces).then(|| {
        (store.all_traces())
            .filter(|trace| trace.path.starts_with(prefix))
            .map(Entry::Trace)
    });
    let log_paths = wants(Kind::Logs).then(|| {
        (logs.paths())
            .filter(|path| path.starts_with(prefix))
            .map(|path| Entry::Log(path, logs.get(path).map_or(0, |logs| logs.entries.len())))
    });
    let announced = wants(Kind::Actions).then(|| {
        (actions.paths())
            .filter(|path| path.starts_with(prefix))
            .flat_map(|path| actions.announcers(path))
            .map(Entry::Action)
    });
    let mut page: Vec<Entry<'_>> = (traces.into_iter().flatten())
        .chain(log_paths.into_iter().flatten())
        .chain(announced.into_iter().flatten())
        .skip(cursor)
        .take(limit + 1)
        .collect();
    let more = page.len() > limit;
    page.truncate(limit);

    let (mut trace_list, mut log_list, mut action_list) = (vec![], vec![], vec![]);
    for entry in page {
        match entry {
            Entry::Trace(trace) => trace_list.push(trace_entry(store, &trace)),
            Entry::Log(path, records) => log_list.push(json!({"path": path, "records": records})),
            Entry::Action(announced) => {
                let mut action = json!(announced.descriptor);
                action["source"] = json!(announced.source);
                action_list.push(action);
            }
        }
    }
    let mut answer = json!({});
    for (kind, key, entries) in [
        (Kind::Traces, "traces", trace_list),
        (Kind::Logs, "logs", log_list),
        (Kind::Actions, "actions", action_list),
    ] {
        if wants(kind) {
            answer[key] = json!(entries);
        }
    }
    if more {
        answer["next_cursor"] = json!((cursor + limit).to_string());
    }
    Ok(with_notes(answer, notes))
}

fn trace_entry(store: &dyn Store, trace: &Trace<'_>) -> Value {
    let path = trace.path;
    let mut entry = json!({
        "path": path,
        "samples": trace.samples.len(),
    });
    // a declared trace without samples has no kind yet
    if !trace.is_declared() {
        entry["kind"] = json!(trace.samples.type_label());
    }
    if let Some(unit) = store.unit(path) {
        entry["unit"] = json!(unit);
    }
    if let Some(labels) = store.labels(path) {
        entry["labels"] = json!(labels);
    }
    if let Some((low, high)) = store.expected(path) {
        entry["expected"] = json!([low, high]);
    }
    entry
}

/// A number as JSON: its label if it has one, a gap as `null`.
fn number_value(number: Number, labels: Option<&Labels>) -> Value {
    if let Some(label) = labels.and_then(|labels| number.label(labels)) {
        return json!(label);
    }
    match number {
        Number::Null => Value::Null,
        Number::Int(value) => json!(value),
        Number::Uint(value) => json!(value),
        Number::Float(value) => json!(value),
        Number::Bool(value) => json!(value),
    }
}

/// The samples of a trace to read: their times, their values as JSON and which of them
/// lie in the range asked for.
struct Column<'a> {
    timestamps: &'a [u64],
    value: Box<dyn Fn(usize) -> Value + 'a>,
    within: Range<usize>,
    /// The numbers, if they are to be plotted: no bools, no labels.
    plain: Option<Series<'a>>,
}

fn column<'a>(store: &'a dyn Store, path: &str, range: (u64, u64)) -> Result<Column<'a>, String> {
    let window = Window::between(range.0, range.1);
    if let Some(trace) = store.trace(path, window).data {
        let value: Box<dyn Fn(usize) -> Value + 'a> = match trace.samples {
            Samples::Arrays { .. } => {
                return Err(format!(
                    "{path} is an array: read one element, e.g. {path}[0]."
                ));
            }
            Samples::Strings(strings) => {
                Box::new(|index| strings.get(index).map_or(Value::Null, Value::from))
            }
            // declared without samples, or only nulls so far
            Samples::Empty(_) => Box::new(|_| Value::Null),
            Samples::Numbers(_) => return numbers_column(store, path, window, range),
        };
        return Ok(Column {
            timestamps: trace.timestamps,
            value,
            within: trace.within(range),
            plain: None,
        });
    }
    numbers_column(store, path, window, range)
}

/// The column of the numeric trace or the array element at `path`.
fn numbers_column<'a>(
    store: &'a dyn Store,
    path: &str,
    window: Window,
    range: (u64, u64),
) -> Result<Column<'a>, String> {
    let series = store
        .series(path, window)
        .data
        .ok_or_else(|| format!("No trace {path}: call `list` to see the paths that exist."))?;
    let labels = store.labels(path).filter(|labels| !labels.is_empty());
    let plain = (series.kind != NumberKind::Bool && labels.is_none()).then_some(series);
    Ok(Column {
        timestamps: series.timestamps,
        value: Box::new(move |index| number_value(series.number(index), labels)),
        within: series.within(range),
        plain,
    })
}

/// The samples of the trace at `path` from `range` nanoseconds: the points of a numeric
/// trace thinned to at most `max_points`, else its changes up to `max_points`.
pub(super) fn trace_window(
    store: &dyn Store,
    path: &str,
    range: (u64, u64),
    max_points: usize,
) -> Result<Value, String> {
    let origin = store.origin().unwrap_or(0);
    let column = column(store, path, range)?;
    let samples = column.within.len();
    if let Some(series) = column.plain {
        let points: Vec<Value> = (series.slice(column.within))
            .thin(origin, (max_points / 4).max(1))
            .into_iter()
            .map(|[x, y]| json!([x, y]))
            .collect();
        return Ok(json!({
            "path": path,
            "samples": samples,
            "thinned": points.len() < samples,
            "points": points,
        }));
    }
    let (mut changes, mut last, mut next_from) = (vec![], None, None);
    for index in column.within {
        let value = (column.value)(index);
        if last.as_ref() == Some(&value) {
            continue;
        }
        let t = seconds_since(origin, column.timestamps[index]);
        if changes.len() == max_points {
            next_from = Some(t);
            break;
        }
        changes.push(json!([t, value]));
        last = Some(value);
    }
    let mut answer = json!({
        "path": path,
        "samples": samples,
        "changes": changes,
        "more": next_from.is_some(),
    });
    if let Some(t) = next_from {
        answer["next_from"] = json!(t);
    }
    Ok(answer)
}

/// A range of a trace, or the value at a time.
pub(super) fn read_trace(store: &dyn Store, args: ReadTrace) -> Result<Value, String> {
    let origin = store.origin().unwrap_or(0);
    let path = &args.path;
    if let Some(at) = args.at {
        if args.from.is_some() || args.to.is_some() {
            return Err("`at` reads one value: leave out `from` and `to`.".to_owned());
        }
        let t = timestamp_at(origin, at);
        let column = column(store, path, (t, t))?;
        let index = column.timestamps.partition_point(|&time| time <= t);
        let index = index
            .checked_sub(1)
            .ok_or_else(|| match column.timestamps {
                [] => format!("{path} has no samples yet."),
                _ => format!(
                    "{path} has no value at {at} s: it starts later, see `status` for the span."
                ),
            })?;
        return Ok(json!({
            "path": path,
            "t": seconds_since(origin, column.timestamps[index]),
            "value": (column.value)(index),
        }));
    }
    let mut notes = vec![];
    let max_points = limit("max_points", args.max_points, 100, 4..=1000, &mut notes);
    let from = args.from.map_or(0, |seconds| timestamp_at(origin, seconds));
    let to = args
        .to
        .map_or(u64::MAX, |seconds| timestamp_at(origin, seconds));
    let answer = trace_window(store, path, (from, to), max_points)?;
    Ok(with_notes(answer, notes))
}

/// The log records that pass the filters, in time order.
pub(super) fn read_logs(store: &dyn Store, args: ReadLogs) -> Result<Value, String> {
    let mut notes = vec![];
    let limit = limit("limit", args.limit, 50, 1..=500, &mut notes);
    let cursor = cursor(args.cursor.as_deref())?;
    let pattern = (args.pattern.as_deref())
        .map(regex::Regex::new)
        .transpose()
        .map_err(|error| format!("Bad `pattern`: {error}"))?;
    let min_level = args.min_level.map(LogLevel::from);
    let origin = store.origin().unwrap_or(0);
    let from = args.from.map_or(0, |seconds| timestamp_at(origin, seconds));
    let to = (args.to).map_or(u64::MAX, |seconds| {
        timestamp_at(origin, seconds).saturating_add(1)
    });
    let logs = store.logs_in(Window::between(from, to)).data;
    let paths: Vec<&str> = match &args.paths {
        Some(paths) => paths.iter().map(String::as_str).collect(),
        None => logs.paths().collect(),
    };
    let end = cursor.saturating_add(limit);
    let mut records: Vec<(&str, &LogEntry)> = vec![];
    for path in paths {
        let Some(path_logs) = logs.get(path) else {
            continue;
        };
        records.extend(
            (path_logs.between(from, to).iter())
                .filter(|entry| {
                    min_level.is_none_or(|level| entry.level >= level)
                        && pattern
                            .as_ref()
                            .is_none_or(|re| re.is_match(&entry.message))
                })
                .take(end.saturating_add(1))
                .map(|entry| (path, entry)),
        );
    }
    records.sort_by_key(|(_, entry)| entry.time);
    let more = records.len() > end;
    let records: Vec<Value> = (records.into_iter().skip(cursor).take(limit))
        .map(|(path, entry)| record(origin, path, entry))
        .collect();
    let mut answer = json!({"records": records});
    if more {
        answer["next_cursor"] = json!(end.to_string());
    }
    Ok(with_notes(answer, notes))
}

fn record(origin: u64, path: &str, entry: &LogEntry) -> Value {
    json!({
        "t": seconds_since(origin, entry.time),
        "path": path,
        "level": entry.level.as_str().to_lowercase(),
        "message": entry.message,
    })
}

/// The 11 newest log records at or before `t` nanoseconds, of `path` or of all paths,
/// in time order.
pub(super) fn records_before(store: &dyn Store, t: u64, path: Option<&str>) -> Value {
    let origin = store.origin().unwrap_or(0);
    let end = t.saturating_add(1);
    let logs = store.logs_in(Window::between(0, end)).data;
    let paths: Vec<&str> = path.map_or_else(|| logs.paths().collect(), |path| vec![path]);
    let mut records: Vec<(&str, &LogEntry)> = (paths.into_iter())
        .filter_map(|path| Some((path, logs.get(path)?)))
        .flat_map(|(path, logs)| {
            let logs = logs.between(0, end);
            let skip = logs.len().saturating_sub(11);
            logs[skip..].iter().map(move |entry| (path, entry))
        })
        .collect();
    records.sort_by_key(|(_, entry)| entry.time);
    let skip = records.len().saturating_sub(11);
    let records: Vec<Value> = (records.drain(skip..))
        .map(|(path, entry)| record(origin, path, entry))
        .collect();
    json!({"records": records})
}
