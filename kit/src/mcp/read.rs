//! The tools that read the store: `list`, `read_trace` and `read_logs`, with the limits
//! of their answers and the conversion of times.

use crate::store::actions::Announced;
use crate::store::logs::{LogEntry, LogLevel};
use crate::store::numbers::{Labels, Number, NumberKind};
use crate::store::query::checked;
use crate::store::query::reduce::{self, Ranked};
use crate::store::time_base::{seconds_since, timestamp_at};
use crate::store::{Datum, Every, M4, Pick, Sample, Store, Trace, TraceKind};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::ops::RangeInclusive;

/// The refusal of a read while nothing is kept, and the note of `list`.
pub(super) const NOT_RECORDED: &str = "Nothing is recorded: call `record` with `on: true` first, \
    so that the samples that arrive are kept. Then read again.";

/// The most buckets `read_trace` answers with: more is refused, not cut, as a cut step
/// would answer another question.
const MAX_BUCKETS: u64 = 1000;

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
    /// Instead of points, buckets of this many seconds, at whole steps since the origin.
    every_s: Option<f64>,
    /// Instead of points, this many buckets of equal length, 1 to 1000.
    buckets: Option<usize>,
    /// What each bucket gives, `count`, `min`, `max` and `mean` by default. Without
    /// `every_s` and `buckets`, of the whole range as one bucket.
    aggregates: Option<Vec<Aggregate>>,
    /// Quantiles from 0 to 1 each bucket gives as `p50`, `p99`, exact as numpy's default.
    /// Without `every_s` and `buckets`, of the whole range as one bucket.
    quantiles: Option<Vec<f64>>,
    /// What a bucket without samples gives, of the buckets above.
    fill: Option<EmptyBuckets>,
}

/// An aggregate of a bucket of `read_trace`.
#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Aggregate {
    /// The samples with a finite value.
    Count,
    /// The first sample with a finite value, as `[t, value]`.
    First,
    /// The last sample with a finite value, as `[t, value]`.
    Last,
    /// The sample with the lowest value, as `[t, value]`.
    Min,
    /// The sample with the highest value, as `[t, value]`.
    Max,
    /// The mean, each sample weighed once.
    Mean,
    /// The root mean square, each sample weighed once.
    Rms,
    /// The standard deviation, each sample weighed once.
    Stddev,
    /// The mean, each value weighed by the time it holds, as the stats of a plot.
    MeanTime,
    /// The root mean square, weighed by time.
    RmsTime,
    /// The standard deviation, weighed by time.
    StddevTime,
}

impl Aggregate {
    /// Its name in the answer.
    fn name(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::First => "first",
            Self::Last => "last",
            Self::Min => "min",
            Self::Max => "max",
            Self::Mean => "mean",
            Self::Rms => "rms",
            Self::Stddev => "stddev",
            Self::MeanTime => "mean_time",
            Self::RmsTime => "rms_time",
            Self::StddevTime => "stddev_time",
        }
    }

    /// Whether it is of the mean and the variance.
    fn of_moments(self) -> bool {
        !matches!(
            self,
            Self::Count | Self::First | Self::Last | Self::Min | Self::Max
        )
    }
}

/// What a bucket of `read_trace` without samples gives.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum EmptyBuckets {
    /// Nothing: the bucket is left out.
    #[default]
    None,
    /// The bucket with `null` for each aggregate.
    Null,
    /// The last sample before the bucket: its value with its own time, a count of 0.
    Previous,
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
    let logs = store.logs(None);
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
        "samples": trace.samples,
    });
    // a declared trace without samples has no kind yet
    if trace.kind != TraceKind::Declared {
        entry["kind"] = json!(trace.kind.label());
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

/// A value as JSON: a text as it is, a number as [`number_value`] writes it.
fn datum_value(value: Datum, labels: Option<&Labels>) -> Value {
    match value {
        Datum::Text(text) => Value::from(&*text),
        value => number_value(value.number(), labels),
    }
}

/// The labels of the trace at `path`, if it has any.
fn labels_of<'a>(store: &'a dyn Store, path: &str) -> Option<&'a Labels> {
    store.labels(path).filter(|labels| !labels.is_empty())
}

/// Whether the trace at `path` holds numbers to be plotted: no bools, no labels. An
/// error for an array, which is read by element, and for a path not held.
pub(super) fn plain(store: &dyn Store, path: &str) -> Result<bool, String> {
    let trace = store
        .trace(path)
        .ok_or_else(|| format!("No trace {path}: call `list` to see the paths that exist."))?;
    match trace.kind {
        TraceKind::Arrays { .. } => Err(format!(
            "{path} is an array: read one element, e.g. {path}[0]."
        )),
        TraceKind::Numbers(kind) => {
            Ok(kind != NumberKind::Bool && labels_of(store, path).is_none())
        }
        // declared without samples, or only nulls so far
        TraceKind::Strings | TraceKind::Declared | TraceKind::Nulls => Ok(false),
    }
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
    let plain = plain(store, path)?;
    let samples = samples(store, path, range);
    if plain {
        let points: Vec<Value> = points(store, path, range, origin, max_points)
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
    let runs = checked::runs(store, path, range, 0, max_points).unwrap_or_default();
    let labels = labels_of(store, path);
    let changes: Vec<Value> = (runs.runs.into_iter())
        .map(|run| {
            let value = run
                .value
                .map_or(Value::Null, |value| datum_value(value, labels));
            json!([seconds_since(origin, run.start), value])
        })
        .collect();
    let mut answer = json!({
        "path": path,
        "samples": samples,
        "changes": changes,
        "more": runs.more_from.is_some(),
    });
    if let Some(t) = runs.more_from {
        answer["next_from"] = json!(seconds_since(origin, t));
    }
    Ok(answer)
}

/// How many samples the trace at `path` has in `range` nanoseconds, those without a
/// value too.
fn samples(store: &dyn Store, path: &str, range: (u64, u64)) -> usize {
    let m4 = checked::m4(store, path, range, Every::All, 1);
    m4.map_or(0, |m4| {
        m4.count.iter().chain(&m4.gaps).sum::<u64>() as usize
    })
}

/// The buckets of the trace at `path` in `range` nanoseconds that `args` ask for, each
/// with its start and its aggregates.
fn buckets(store: &dyn Store, args: &ReadTrace, range: (u64, u64)) -> Result<Value, String> {
    let origin = store.origin().unwrap_or(0);
    let path = &args.path;
    plain(store, path)?;
    let (every, every_s) = every(args, origin, range)?;
    let quantiles = args.quantiles.as_deref().unwrap_or_default();
    if let Some(q) = quantiles.iter().find(|q| !(0.0..=1.0).contains(*q)) {
        return Err(format!("Quantile {q} is not from 0 to 1."));
    }
    let aggregates = (args.aggregates.as_deref()).unwrap_or(&[
        Aggregate::Count,
        Aggregate::Min,
        Aggregate::Max,
        Aggregate::Mean,
    ]);
    let mut names: Vec<String> = (aggregates.iter())
        .map(|aggregate| aggregate.name().to_owned())
        .collect();
    // 0.999 as p99.9, without the digits of the binary fraction
    names.extend(
        quantiles
            .iter()
            .map(|q| format!("p{}", (q * 1e8).round() / 1e6)),
    );
    let moments = aggregates.iter().any(|aggregate| aggregate.of_moments());
    let labels = labels_of(store, path);
    let numbers =
        (store.trace(path)).is_some_and(|trace| matches!(trace.kind, TraceKind::Numbers(_)));
    let m4 = checked::m4(store, path, range, every, 1);
    let buckets: Vec<Value> = m4.map_or_else(Vec::new, |m4| {
        (0..m4.starts.len())
            .filter_map(|i| {
                let start = m4.starts[i];
                let span = (start, m4.starts.get(i + 1).map_or(range.1, |next| next - 1));
                let summary = match args.fill.unwrap_or_default() {
                    _ if m4.count[i] + m4.gaps[i] > 0 => {
                        let wants = (moments, !quantiles.is_empty());
                        Summary::of(store, path, &m4, i, span, wants)
                    }
                    EmptyBuckets::None => return None,
                    EmptyBuckets::Null => Summary::previous(None, false),
                    EmptyBuckets::Previous => Summary::previous(
                        (start.checked_sub(1)).and_then(|t| store.at(path, t, Pick::AtOrBefore)),
                        numbers,
                    ),
                };
                Some(summary.bucket(start, aggregates, quantiles, &names, origin, labels))
            })
            .collect()
    });
    let mut answer = json!({
        "path": path,
        "samples": samples(store, path, range),
        "buckets": buckets,
    });
    if let Some(every_s) = every_s {
        answer["every_s"] = json!(every_s);
    }
    Ok(answer)
}

/// What a bucket of `read_trace` gives its aggregates from.
struct Summary {
    /// `None` in a bucket kept without samples.
    count: Option<u64>,
    /// The first, last, lowest and highest sample.
    selected: [Option<(u64, Number)>; 4],
    /// The mean and the variance by count and by time.
    moments: [Option<(f64, f64)>; 2],
    ranked: Ranked,
}

impl Summary {
    /// Of the `i`th bucket of `m4` of the trace at `path` over `span`, with the moments
    /// and the values ranked for the quantiles if `wants` them.
    fn of(
        store: &dyn Store,
        path: &str,
        m4: &M4,
        i: usize,
        span: (u64, u64),
        (moments, quantiles): (bool, bool),
    ) -> Self {
        // a value holds until the next bucket, as far as the range in the last
        let until = m4.starts.get(i + 1).copied().unwrap_or(span.1);
        let moments = moments
            .then(|| reduce::moments(store, path, span, until))
            .flatten();
        let finite = quantiles
            .then(|| reduce::finite(store, path, span))
            .flatten();
        Self {
            count: Some(m4.count[i]),
            selected: [m4.first[i], m4.last[i], m4.min[i], m4.max[i]],
            // by time only where a value holds for some time
            moments: moments.map_or([None; 2], |[by_count, by_time]| {
                let by_count = by_count.mean_variance();
                let by_time = by_time.mean_variance().filter(|_| by_time.weight > 0.0);
                [by_count, by_time.or(by_count)]
            }),
            ranked: Ranked::new(finite.unwrap_or_default()),
        }
    }

    /// Of a bucket without samples: the sample `previous` to it with a count of 0 and
    /// the moments of its value alone, else nulls; selected only of a trace of `numbers`.
    fn previous(previous: Option<Sample>, numbers: bool) -> Self {
        let selected = previous.as_ref().and_then(|sample| match sample.value {
            Datum::Number(number) if numbers => Some((sample.time, number)),
            _ => None,
        });
        let value = previous
            .as_ref()
            .map(|sample| sample.value.number().as_f64());
        let value = value.filter(|value| value.is_finite());
        Self {
            count: previous.map(|_| 0),
            selected: [selected; 4],
            moments: [value.map(|value| (value, 0.0)); 2],
            ranked: Ranked::new(value.into_iter().collect()),
        }
    }

    /// The bucket that starts at `start` as JSON: its start and each of `aggregates` and
    /// `quantiles` by its name in `names`, a selected sample as `[t, value]`.
    fn bucket(
        mut self,
        start: u64,
        aggregates: &[Aggregate],
        quantiles: &[f64],
        names: &[String],
        origin: u64,
        labels: Option<&Labels>,
    ) -> Value {
        let mut bucket = json!({"t": seconds_since(origin, start)});
        let sample = |selected: Option<(u64, Number)>| {
            selected.map_or(Value::Null, |(t, number)| {
                json!([seconds_since(origin, t), number_value(number, labels)])
            })
        };
        let moment = |weight: usize, of: fn(f64, f64) -> f64| {
            json!((self.moments[weight]).map_or(f64::NAN, |(mean, variance)| of(mean, variance)))
        };
        let [mean, rms, stddev]: [fn(f64, f64) -> f64; 3] = [
            |mean, _| mean,
            |mean, variance| (variance + mean * mean).sqrt(),
            |_, variance| variance.sqrt(),
        ];
        for (aggregate, name) in aggregates.iter().zip(names) {
            bucket[name] = match aggregate {
                Aggregate::Count => json!(self.count),
                Aggregate::First => sample(self.selected[0]),
                Aggregate::Last => sample(self.selected[1]),
                Aggregate::Min => sample(self.selected[2]),
                Aggregate::Max => sample(self.selected[3]),
                Aggregate::Mean => moment(0, mean),
                Aggregate::Rms => moment(0, rms),
                Aggregate::Stddev => moment(0, stddev),
                Aggregate::MeanTime => moment(1, mean),
                Aggregate::RmsTime => moment(1, rms),
                Aggregate::StddevTime => moment(1, stddev),
            };
        }
        for (&q, name) in quantiles.iter().zip(&names[aggregates.len()..]) {
            bucket[name] = json!(self.ranked.quantile(q));
        }
        bucket
    }
}

/// The cut of `range` nanoseconds that `every_s` or `buckets` of `args` ask for, the
/// whole range without them, with the length of a bucket in seconds. Refused for both,
/// and for more than [`MAX_BUCKETS`] with the smallest step that gives at most that.
fn every(
    args: &ReadTrace,
    origin: u64,
    (start, stop): (u64, u64),
) -> Result<(Every, Option<f64>), String> {
    let span = stop.saturating_sub(start);
    let fewer = || {
        let step = smallest_step(start.saturating_sub(origin), stop.saturating_sub(origin));
        format!(
            "`every_s` {} or more gives at most {MAX_BUCKETS}",
            step as f64 / 1e9
        )
    };
    match (args.every_s, args.buckets) {
        (Some(_), Some(_)) => Err("Give `every_s` or `buckets`, not both.".to_owned()),
        (Some(every_s), None) => {
            let step = (every_s * 1e9).round();
            if step < 1.0 {
                return Err(format!("`every_s` {every_s} is less than a nanosecond."));
            }
            let step = step as u64;
            let offset = origin % step;
            // as the store cuts them: from the whole step at or before the start
            let lead = (i128::from(start) - i128::from(offset)).rem_euclid(step.into()) as u128;
            let count = (u128::from(span) + lead) / u128::from(step) + 1;
            if count > MAX_BUCKETS.into() {
                return Err(format!(
                    "`every_s` {every_s} gives {count} buckets, more than {MAX_BUCKETS}: {}.",
                    fewer()
                ));
            }
            Ok((Every::Step { step, offset }, Some(step as f64 / 1e9)))
        }
        (None, Some(0)) => Err("`buckets` must be 1 or more.".to_owned()),
        (None, Some(count)) if count as u64 > MAX_BUCKETS => Err(format!(
            "`buckets` {count} is more than {MAX_BUCKETS}: ask for fewer; {}.",
            fewer()
        )),
        (None, Some(count)) => {
            let every_s = (span as f64 + 1.0) / count as f64 / 1e9;
            Ok((Every::Count(count), Some(every_s)))
        }
        (None, None) => Ok((Every::All, None)),
    }
}

/// The smallest step in nanoseconds whose buckets, at whole steps since the origin, cut
/// `start..=stop` (nanoseconds since the origin) into at most [`MAX_BUCKETS`].
fn smallest_step(start: u64, stop: u64) -> u64 {
    // the buckets are stop / step - start / step + 1; no step below this covers the span
    let mut step = (stop - start) / MAX_BUCKETS + 1;
    loop {
        let first = start / step;
        // the least step whose buckets that start at `first` end in time
        let fits = (stop / (first + MAX_BUCKETS) + 1).max(step);
        if first == 0 || fits <= start / first {
            return fits;
        }
        // none while the first is `first`: on from the step where it is one less
        step = start / first + 1;
    }
}

/// The points of the numeric trace at `path` in `range` nanoseconds, in seconds since
/// `origin`: its samples if they are at most `max_points`, else the selectors of
/// `max_points / 6` buckets of time, which with a gap before and after the values of
/// each stay within it.
fn points(
    store: &dyn Store,
    path: &str,
    (start, stop): (u64, u64),
    origin: u64,
    max_points: usize,
) -> Vec<[f64; 2]> {
    let range = (start, stop);
    let rows = checked::raw(store, path, range, max_points).unwrap_or_default();
    if rows.more_from.is_none() {
        let point = |sample: &crate::store::Sample| {
            [
                seconds_since(origin, sample.time),
                sample.value.number().as_f64(),
            ]
        };
        return rows.samples.iter().map(point).collect();
    }
    let every = Every::Count((max_points / 6).max(1));
    let m4 = checked::m4(store, path, range, every, 1);
    let mut points = m4.map_or_else(Vec::new, |m4| m4.curve((store, path), stop, origin));
    // one bucket of 4 or 5 points at most
    points.truncate(max_points);
    points
}

/// A range of a trace, or the value at a time.
pub(super) fn read_trace(store: &dyn Store, args: ReadTrace) -> Result<Value, String> {
    let origin = store.origin().unwrap_or(0);
    let path = &args.path;
    let bucketed = args.every_s.is_some()
        || args.buckets.is_some()
        || args.aggregates.is_some()
        || args.quantiles.is_some()
        || args.fill.is_some();
    if let Some(at) = args.at {
        if args.from.is_some() || args.to.is_some() || bucketed {
            return Err(
                "`at` reads one value: leave out `from`, `to`, `every_s`, `buckets`, \
                 `aggregates`, `quantiles` and `fill`."
                    .to_owned(),
            );
        }
        let t = timestamp_at(origin, at);
        plain(store, path)?;
        let sample = |pick| store.at(path, t, pick);
        let sample = sample(Pick::AtOrBefore).ok_or_else(|| match sample(Pick::AtOrAfter) {
            None => format!("{path} has no samples yet."),
            Some(_) => format!(
                "{path} has no value at {at} s: it starts later, see `status` for the span."
            ),
        })?;
        return Ok(json!({
            "path": path,
            "t": seconds_since(origin, sample.time),
            "value": datum_value(sample.value, labels_of(store, path)),
        }));
    }
    // open ends at those of the data, so that buckets cut the data
    let (first, newest) = store.time_span().unwrap_or((0, u64::MAX));
    let start = (args.from).map_or(first, |seconds| timestamp_at(origin, seconds));
    let stop = (args.to).map_or(newest, |seconds| timestamp_at(origin, seconds));
    if bucketed {
        return buckets(store, &args, (start, stop));
    }
    let mut notes = vec![];
    let max_points = limit("max_points", args.max_points, 100, 4..=1000, &mut notes);
    let answer = trace_window(store, path, (start, stop), max_points)?;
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
    let logs = store.logs(Some((from, to)));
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
    let logs = store.logs(Some((0, end)));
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
