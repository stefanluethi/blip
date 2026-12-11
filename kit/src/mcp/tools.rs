//! The tools of the server: the list clients see, and running one on the session.

use super::layout::{self, WriteLayout};
use super::read::{self, Level, NOT_RECORDED, limit, with_notes};
use crate::proto::{Data, ParamKind};
use crate::store::actions::{ActionId, Outcome};
use crate::store::recording::FileReader;
use crate::store::session::{Session, SourceEvent, SourceId};
use crate::store::time_base::{TimeBase, seconds_since};
use crate::store::triggers::{Condition, Edge, State, Trigger};
use crate::store::websocket::{WebSocket, name_of};
use crate::store::{Ingest, Store};
use rmcp::model::Tool;
use schemars::JsonSchema;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// How long `connect` waits for the connection to open, in seconds.
const CONNECT_WAIT: f64 = 5.0;
/// The longest a call may wait, in seconds.
const MAX_TIMEOUT: f64 = 600.0;
/// The refusal of `invoke` and `wait` while nothing is kept.
const NOT_RECORDING: &str = "Not recording: call `record` with `on: true` first, so that \
    the samples that arrive are kept. Then call again.";

/// What a tool answers: at once, or when what it waits for happens or its deadline
/// passes, in seconds of the clock of the application.
pub(super) enum Reply {
    Now(Value),
    Later(Waiting, f64),
}

/// What a call that has not answered yet waits for.
pub(super) enum Waiting {
    /// The source to open.
    Connect { id: SourceId, url: String },
    /// The answer of the target to the latest invocation.
    Invoke { id: ActionId, notes: Vec<String> },
    /// The trigger of a `wait`, with how to read the window of its hit: a log window if
    /// `log`, else the trace at `path`.
    Wait {
        trigger: Trigger,
        path: Option<String>,
        log: bool,
        before_s: f64,
        max_points: usize,
        notes: Vec<String>,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Connect {
    /// The WebSocket address, e.g. `ws://127.0.0.1:3000/ws/outpost`.
    url: String,
    /// The name of the connection, the last part of the address by default.
    name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Disconnect {
    /// The name of the connection, see `status`.
    name: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Invoke {
    /// The path of the action, see `list`.
    action: String,
    /// The connection that announces the action, needed when several do.
    source: Option<String>,
    /// The values of the parameters of the action by name, e.g. `{"speed": 1.5}`.
    #[serde(default)]
    args: Map<String, Value>,
    /// `true` to carry out an action that asks for confirmation.
    confirmed: Option<bool>,
    /// Seconds to wait for the answer, 5 by default, 0 to 600.
    timeout_s: Option<f64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
enum ConditionArg {
    /// The numeric trace `path` reaches `level` in the direction of `edge`.
    Crosses {
        path: String,
        level: f64,
        edge: EdgeArg,
    },
    /// The trace `path` holds `state`: a bool, a number, or a text, which is also a
    /// label of a number.
    Equals { path: String, state: StateArg },
    /// A log record whose message matches `pattern`, a regular expression that is case
    /// sensitive unless it starts with `(?i)`.
    Log {
        pattern: String,
        path: Option<String>,
        min_level: Option<Level>,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum EdgeArg {
    Rising,
    Falling,
}

#[derive(Deserialize, JsonSchema)]
#[serde(untagged)]
enum StateArg {
    Bool(bool),
    Number(f64),
    Text(String),
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Wait {
    /// What to wait for.
    condition: ConditionArg,
    /// Seconds to wait at most, 0 to 600.
    timeout_s: f64,
    /// Seconds of the trace before the hit in the window of the answer, 1 by default.
    before_s: Option<f64>,
    /// How many points the window of a trace has at most, 100 by default, 4 to 1000.
    max_points: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Record {
    /// `true` to start recording, `false` to stop.
    on: bool,
    /// With `on: false`, the file to save the recording to.
    path: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenRecording {
    /// The recording file to open.
    path: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Status {}

/// A tool with the input schema of its arguments `A`.
fn tool<A: JsonSchema>(name: &'static str, description: &'static str) -> Tool {
    let schema = serde_json::to_value(schemars::schema_for!(A)).unwrap_or_default();
    let schema = schema.as_object().cloned().unwrap_or_default();
    Tool::new(name, description, Arc::new(schema))
}

/// The tools of the server.
pub(super) fn list() -> Vec<Tool> {
    vec![
        tool::<Status>(
            "status",
            "Whether blip is recording, whether the data is unsaved, the connections, the \
             span of the data in seconds since the origin, the origin as nanoseconds in \
             `origin_ns` and what the timestamps count from. Times of all tools are \
             seconds since that origin.",
        ),
        tool::<read::List>(
            "list",
            "Lists the traces (path, kind, samples, unit, labels, expected range), the log \
             paths with their record counts and the announced actions. At most `limit` \
             entries, 100 by default and 500 at most; read on with `next_cursor`.",
        ),
        tool::<read::ReadTrace>(
            "read_trace",
            "Reads a trace in seconds since the origin from `status`. A numeric trace gives \
             `points` of [t, value], thinned to at most `max_points` (100 by default, 1000 \
             at most), with `null` for a gap. Bools, labelled numbers and text give their \
             `changes`, read on from `next_from`. `at` gives the value at one time. \
             With `every_s` or `buckets` (1000 at most), `aggregates`, `quantiles` or \
             `fill` it gives `buckets` instead, each with its start `t` and the aggregates, \
             the whole range as one without `every_s` and `buckets`.",
        ),
        tool::<read::ReadLogs>(
            "read_logs",
            "Reads log records in seconds since the origin from `status`, in time order, \
             filtered by path, level and message pattern. At most `limit` records, 50 by \
             default and 500 at most; read on with `next_cursor`.",
        ),
        tool::<Connect>(
            "connect",
            "Connects to a target or outpost by its WebSocket address and answers when the \
             connection is open, or fails within 5 s. Data is kept only while recording: \
             call `record` next.",
        ),
        tool::<Disconnect>("disconnect", "Closes the connection of that name."),
        tool::<Invoke>(
            "invoke",
            "Carries out an action of a target, see `list`, and answers its outcome: \
             accepted, rejected with the reason, or unanswered after `timeout_s`. An action \
             that asks for confirmation runs only with `confirmed: true`. Needs a recording.",
        ),
        tool::<Wait>(
            "wait",
            "Blocks until the condition holds for data that arrives from now on, or \
             `timeout_s` passes (600 s at most), and answers `hit` with the time and a window \
             of the data. Other calls are answered meanwhile, and progress is sent every 10 s: \
             keep `timeout_s` below the timeout of your client. Needs a recording.",
        ),
        tool::<Record>(
            "record",
            "Starts or stops recording. Starting clears the data kept so far. Stopping with \
             `path` saves the recording to that file on the host of the server.",
        ),
        tool::<OpenRecording>(
            "open_recording",
            "Opens a recording file on the host of the server in place of the data and the \
             connections of the session.",
        ),
        tool::<WriteLayout>(
            "write_layout",
            "Writes a presets file with one preset of views for the user, on the host of the \
             server, with the connections of the session. blip opens it with `--layout` or \
             Import in its preset menu.",
        ),
    ]
}

fn parse<A: DeserializeOwned>(tool: &str, args: Map<String, Value>) -> Result<A, String> {
    serde_json::from_value(Value::Object(args))
        .map_err(|error| format!("Bad arguments for {tool}: {error}"))
}

/// Runs `tool` with `args` on `session` at the time `now`: the answer or what to wait
/// for, or what is wrong and what to do. `wake_up` is for the sources it connects.
pub(super) fn run<S: Ingest + Store + Default>(
    session: &mut Session<S>,
    now: f64,
    tool: &str,
    args: Map<String, Value>,
    wake_up: impl Fn() + Send + Sync + 'static,
) -> Result<Reply, String> {
    let value = match tool {
        "status" => {
            parse::<Status>(tool, args)?;
            status(session)
        }
        "list" => read::list(
            &session.store,
            parse(tool, args)?,
            session.waiting_for_record(),
        )?,
        "read_trace" => {
            let args = parse(tool, args)?;
            recorded(session)?;
            read::read_trace(&session.store, args)?
        }
        "read_logs" => {
            let args = parse(tool, args)?;
            recorded(session)?;
            read::read_logs(&session.store, args)?
        }
        "connect" => return connect(session, now, parse(tool, args)?, wake_up),
        "disconnect" => disconnect(session, parse(tool, args)?)?,
        "invoke" => return invoke(session, now, parse(tool, args)?),
        "wait" => return wait(session, now, parse(tool, args)?),
        "record" => record(session, parse(tool, args)?)?,
        "open_recording" => open_recording(session, parse(tool, args)?)?,
        "write_layout" => write_layout(session, parse(tool, args)?)?,
        _ => {
            let names: Vec<_> = list().iter().map(|tool| tool.name.to_string()).collect();
            return Err(format!(
                "Unknown tool {tool}. The tools are {}.",
                names.join(", ")
            ));
        }
    };
    Ok(Reply::Now(value))
}

/// Refuses while the session waits for the user to record.
fn recorded<S: Ingest + Store>(session: &Session<S>) -> Result<(), String> {
    if session.waiting_for_record() {
        return Err(NOT_RECORDED.to_owned());
    }
    Ok(())
}

/// Refuses while the session keeps nothing.
fn recording<S>(session: &Session<S>) -> Result<(), String> {
    if !session.recording {
        return Err(NOT_RECORDING.to_owned());
    }
    Ok(())
}

fn connect<S: Ingest + Store>(
    session: &mut Session<S>,
    now: f64,
    args: Connect,
    wake_up: impl Fn() + Send + Sync + 'static,
) -> Result<Reply, String> {
    let url = args.url;
    let name = args.name.unwrap_or_else(|| name_of(&url).to_owned());
    if session.sources().any(|(_, existing, ..)| existing == name) {
        return Err(format!(
            "A connection named {name} exists: give another `name`."
        ));
    }
    let socket = WebSocket::connect(&url, wake_up)
        .map_err(|error| format!("Cannot connect to {url}: {error}"))?;
    let id = session.add_source(&name, socket);
    session.set_label(id, &url);
    Ok(Reply::Later(
        Waiting::Connect { id, url },
        now + CONNECT_WAIT,
    ))
}

fn disconnect<S: Ingest + Store>(
    session: &mut Session<S>,
    args: Disconnect,
) -> Result<Value, String> {
    let id = (session.sources())
        .find(|(_, name, ..)| *name == args.name)
        .map(|(id, ..)| id)
        .ok_or_else(|| format!("No connection named {}: see `status`.", args.name))?;
    session.remove_source(id);
    Ok(json!({}))
}

fn invoke<S: Ingest + Store>(
    session: &mut Session<S>,
    now: f64,
    args: Invoke,
) -> Result<Reply, String> {
    recording(session)?;
    let action = &args.action;
    let announcers: Vec<_> = (session.store.announced_actions().announcers(action))
        .filter(|announced| {
            args.source
                .as_ref()
                .is_none_or(|source| *source == announced.source)
        })
        .collect();
    let announced = match announcers.as_slice() {
        [] => {
            return Err(format!(
                "No action {action}: call `list` with `kind: actions` to see the announced ones."
            ));
        }
        [announced] => *announced,
        several => {
            let sources: Vec<_> = several.iter().map(|a| a.source.as_str()).collect();
            return Err(format!(
                "{action} is announced by {}: give `source`.",
                sources.join(", ")
            ));
        }
    };
    let descriptor = &announced.descriptor;
    if descriptor.confirm && args.confirmed != Some(true) {
        return Err(format!(
            "{action} asks for confirmation: call again with `confirmed: true` if the user agrees."
        ));
    }
    if !descriptor.enabled {
        let reason = descriptor
            .disabled_reason
            .as_deref()
            .unwrap_or("no reason given");
        return Err(format!("{action} is disabled: {reason}."));
    }
    let id = ActionId::new(&announced.source, action);
    if !session.invoker.is_connected(&id) {
        return Err(format!("{} is not connected: see `status`.", id.source));
    }
    let mut given = args.args;
    let mut values = vec![];
    for param in &descriptor.params {
        let value = (given.remove(&param.name))
            .ok_or_else(|| format!("{action} needs a value for `{}` in `args`.", param.name))?;
        let data: Data = serde_json::from_value(value)
            .map_err(|error| format!("Bad value for `{}`: {error}", param.name))?;
        values.push((
            param.name.clone(),
            match (&param.kind, data) {
                (ParamKind::Float { .. }, Data::Uint(n)) => Data::Float(n as f64),
                (ParamKind::Float { .. }, Data::Int(n)) => Data::Float(n as f64),
                (_, data) => data,
            },
        ));
    }
    if let Some(name) = given.keys().next() {
        let params: Vec<_> = descriptor.params.iter().map(|p| p.name.as_str()).collect();
        return Err(format!(
            "{action} has no parameter `{name}`: its parameters are {params:?}."
        ));
    }
    let mut notes = vec![];
    let timeout = limit(
        "timeout_s",
        args.timeout_s,
        5.0,
        0.0..=MAX_TIMEOUT,
        &mut notes,
    );
    session
        .invoker
        .invoke(&id, descriptor.readback.as_deref(), values, now);
    Ok(Reply::Later(Waiting::Invoke { id, notes }, now + timeout))
}

fn wait<S: Ingest + Store>(session: &Session<S>, now: f64, args: Wait) -> Result<Reply, String> {
    recording(session)?;
    let mut notes = vec![];
    let timeout = limit(
        "timeout_s",
        Some(args.timeout_s),
        0.0,
        0.0..=MAX_TIMEOUT,
        &mut notes,
    );
    let before_s = limit("before_s", args.before_s, 1.0, 0.0..=f64::MAX, &mut notes);
    let max_points = limit("max_points", args.max_points, 100, 4..=1000, &mut notes);
    let condition = match args.condition {
        ConditionArg::Crosses { path, level, edge } => {
            let edge = match edge {
                EdgeArg::Rising => Edge::Rising,
                EdgeArg::Falling => Edge::Falling,
            };
            Condition::Crosses { path, level, edge }
        }
        ConditionArg::Equals { path, state } => {
            let state = match state {
                StateArg::Bool(on) => State::Number(f64::from(on)),
                StateArg::Number(number) => State::Number(number),
                StateArg::Text(text) => State::Text(text),
            };
            Condition::Equals { path, state }
        }
        ConditionArg::Log {
            pattern,
            path,
            min_level,
        } => {
            let pattern = regex::Regex::new(&pattern)
                .map_err(|error| format!("The pattern is no valid regular expression: {error}"))?;
            let min_level = min_level.map(Into::into);
            Condition::Log {
                pattern,
                path,
                min_level,
            }
        }
    };
    let (path, log) = match &condition {
        Condition::Log { path, .. } => (path.clone(), true),
        Condition::Crosses { path, .. } | Condition::Equals { path, .. } => {
            (Some(path.clone()), false)
        }
    };
    let trigger = Trigger::after_now(condition, &session.store);
    let waiting = Waiting::Wait {
        trigger,
        path,
        log,
        before_s,
        max_points,
        notes,
    };
    Ok(Reply::Later(waiting, now + timeout))
}

/// The answer of a call that waited, if it has one at the time `now`: what it waited for
/// happened, or `deadline` passed.
pub(super) fn check<S: Ingest + Store>(
    waiting: &mut Waiting,
    session: &mut Session<S>,
    now: f64,
    deadline: f64,
) -> Option<Result<Value, String>> {
    let late = now >= deadline;
    match waiting {
        Waiting::Connect { id, url } => {
            let id = *id;
            if (session.sources()).any(|(source, _, _, open)| source == id && open) {
                let name = session.sources().find(|(source, ..)| *source == id)?.1;
                return Some(Ok(json!({"name": name})));
            }
            let failure = session.source_events().iter().find_map(|(source, event)| {
                match event {
                    SourceEvent::Failed(reason) => Some(reason.as_str()),
                    SourceEvent::Closed => Some("the connection closed"),
                    _ => None,
                }
                .filter(|_| *source == id)
            });
            if let Some(reason) = failure {
                return Some(Err(format!("Cannot connect to {url}: {reason}")));
            }
            late.then(|| {
                session.remove_source(id);
                Err(format!("{url} did not answer within {CONNECT_WAIT} s"))
            })
        }
        Waiting::Invoke { id, notes } => {
            let outcome = session.invoker.latest(id).map(|latest| &latest.outcome);
            let answer = match outcome {
                Some(Outcome::Accepted(_)) => json!({"outcome": "accepted"}),
                Some(Outcome::Rejected(reason)) => {
                    json!({"outcome": "rejected", "reason": reason})
                }
                _ if late => json!({"outcome": "unanswered"}),
                _ => return None,
            };
            Some(Ok(with_notes(answer, std::mem::take(notes))))
        }
        Waiting::Wait {
            trigger,
            path,
            log,
            before_s,
            max_points,
            notes,
        } => {
            if !session.recording {
                return Some(Err(NOT_RECORDING.to_owned()));
            }
            let store = &session.store;
            let Some(t) = trigger.check(store) else {
                return late.then(|| Ok(with_notes(json!({"hit": false}), std::mem::take(notes))));
            };
            let notes = std::mem::take(notes);
            let window = if *log {
                Ok(read::records_before(store, t, path.as_deref()))
            } else {
                let newest = store.time_span().map_or(t, |(_, newest)| newest);
                let from = t.saturating_sub((*before_s * 1e9) as u64);
                let path = path.as_deref().expect("a trace condition has a path");
                read::trace_window(store, path, (from, newest), *max_points)
            };
            let origin = store.origin().unwrap_or(0);
            Some(window.map(|window| {
                let answer = json!({"hit": true, "t": seconds_since(origin, t), "window": window});
                with_notes(answer, notes)
            }))
        }
    }
}

fn record<S: Ingest + Store>(session: &mut Session<S>, args: Record) -> Result<Value, String> {
    if args.on {
        if args.path.is_some() {
            return Err("`path` saves a recording: use it with `on: false`.".to_owned());
        }
        if session.open_sources().is_empty() && !session.recording {
            return Err("Nothing to record: call `connect` first.".to_owned());
        }
        session.set_recording(true, true);
        return Ok(json!({"recording": true}));
    }
    session.set_recording(false, true);
    let mut answer = json!({"recording": false, "messages": session.recorder.messages()});
    if let Some(path) = args.path {
        std::fs::write(&path, session.recorder.to_file())
            .map_err(|error| format!("Cannot write {path}: {error}"))?;
        session.mark_saved();
        answer["path"] = json!(path);
    }
    Ok(answer)
}

fn open_recording<S: Ingest + Store + Default>(
    session: &mut Session<S>,
    args: OpenRecording,
) -> Result<Value, String> {
    let path = args.path;
    let file = std::fs::read(&path).map_err(|error| format!("Cannot read {path}: {error}"))?;
    let mut reader =
        FileReader::new(file).map_err(|error| format!("{path} cannot be opened: {error}"))?;
    let ids: Vec<_> = session.sources().map(|(id, ..)| id).collect();
    for id in ids {
        session.remove_source(id);
    }
    let mut store = S::default();
    reader.read(|| true, &mut store);
    let (recorder, loaded) = reader.finish();
    session.start_fresh(store, recorder);
    for (level, text) in &loaded.notices {
        session.notify(*level, text.clone());
    }
    let mut answer = json!({"messages": loaded.messages, "span": span(&session.store)});
    if let Some(problem) = loaded.problem {
        answer["problem"] = json!(problem);
    }
    Ok(answer)
}

fn write_layout<S: Ingest + Store>(
    session: &Session<S>,
    args: WriteLayout,
) -> Result<Value, String> {
    if args.views.is_empty() {
        return Err("No views: give at least one in `views`.".to_owned());
    }
    let preset = args.preset.unwrap_or_else(|| {
        format!(
            "blip-mcp {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        )
    });
    let connections: Vec<_> = (session.sources())
        .map(|(_, name, label, _)| (name, label))
        .collect();
    let file = layout::presets_file(
        &preset,
        &args.views,
        args.arrange.unwrap_or_default(),
        &connections,
    );
    let bytes = serde_json::to_vec_pretty(&file).unwrap_or_default();
    std::fs::write(&args.path, bytes)
        .map_err(|error| format!("Cannot write {}: {error}", args.path))?;
    Ok(json!({"path": args.path, "preset": preset}))
}

/// The first and the newest time of the data in seconds since the origin.
fn span(store: &impl Store) -> Option<[f64; 2]> {
    let (first, last) = store.time_span()?;
    let origin = store.origin()?;
    Some([seconds_since(origin, first), seconds_since(origin, last)])
}

fn status<S: Ingest + Store>(session: &Session<S>) -> Value {
    let store = &session.store;
    let origin = store.origin();
    let connections: Vec<Value> = (session.sources())
        .map(|(_, name, label, open)| json!({"name": name, "url": label, "open": open}))
        .collect();
    json!({
        "recording": session.recording,
        "unsaved": session.is_unsaved(),
        "connections": connections,
        "span": span(store),
        "origin_ns": origin.map(|origin| origin.to_string()),
        "time_base": store.time_base().map(|base| match base {
            TimeBase::Unix => "epoch",
            TimeBase::SinceBoot => "boot",
        }),
    })
}
