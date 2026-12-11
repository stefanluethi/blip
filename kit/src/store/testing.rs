//! Helpers of the tests of the store and the views: samples into [`Traces`], typed
//! messages into a [`MemoryStore`], with the same inputs and answer as the byte entry of
//! the parser gives, and a store that records what it is given and asked.

use crate::proto;

use super::actions::Actions;
use super::ingest::Ingest;
use super::logs::Logs;
use super::numbers::Labels;
use super::protocol::Parser;
use super::said::Said;
use super::source::{Inbox, Source};
use super::time_base::TimeBase;
use super::traces::Traces;
use super::{
    Agg, Answer, Every, Input, Level, Loaded, MemoryStore, Pick, Query, Select, Store, Times,
    Trace, said,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Appends a sample of `value` at `path` and `timestamp` to `traces`.
pub(crate) fn append(traces: &mut Traces, timestamp: u64, path: &str, value: proto::Data) {
    traces.append(&proto::Sample {
        timestamp,
        path: path.to_owned(),
        value,
    });
}

/// The `q` quantile of the ascending `sorted` as numpy's default: linear between the
/// values around `(n − 1)·q`, worked out directly to check the store against.
pub(crate) fn quantile(sorted: &[f64], q: f64) -> f64 {
    let at = (sorted.len() - 1) as f64 * q;
    let below = at.floor() as usize;
    let fraction = at - below as f64;
    if fraction == 0.0 {
        return sorted[below];
    }
    sorted[below] + fraction * (sorted[below + 1] - sorted[below])
}

/// Hands `message`, received from `source`, to `store` as recording.
pub(crate) fn receive(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
) -> Option<proto::ActionResult> {
    apply(store, source, message, true)
}

/// Hands `message` to `store` as while not recording: the samples are dropped.
pub(crate) fn receive_unrecorded(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
) -> Option<proto::ActionResult> {
    apply(store, source, message, false)
}

fn apply(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
    recording: bool,
) -> Option<proto::ActionResult> {
    let mut result = None;
    Parser::default().message(message, recording, |said| {
        match said {
            Said::ActionResult(answer) => result = Some(answer.clone()),
            Said::Unreadable { name, .. } if recording && name == Some("Samples") => {
                store.notify(Level::Error, said::malformed_block(source));
            }
            _ => {}
        }
        if let Some(input) = said.input() {
            store.ingest(source, input);
        }
    });
    result
}

/// What a [`Scripted`] source hands to its inbox.
pub(crate) enum Told {
    Opened,
    Frame(Vec<u8>),
    Message(proto::Message),
    Closed,
    Failed(String),
}

/// A source made in the test: tells what is queued for it and keeps what it was sent.
#[derive(Default, Clone)]
pub(crate) struct Scripted {
    events: Rc<RefCell<VecDeque<Told>>>,
    pub(crate) sent: Rc<RefCell<Vec<proto::Request>>>,
    pub(crate) closed: Rc<RefCell<bool>>,
}

impl Scripted {
    pub(crate) fn tell(&self, event: Told) {
        self.events.borrow_mut().push_back(event);
    }
}

impl Source for Scripted {
    fn poll(&mut self, inbox: &mut Inbox<'_>) {
        while let Some(told) = self.events.borrow_mut().pop_front() {
            match told {
                Told::Opened => inbox.opened(),
                Told::Frame(frame) => inbox.frame(&frame),
                Told::Message(message) => inbox.message(&message),
                Told::Closed => inbox.closed(),
                Told::Failed(reason) => inbox.failed(reason),
            }
        }
    }

    fn send(&mut self, request: &proto::Request) {
        self.sent.borrow_mut().push(request.clone());
    }

    fn close(&mut self) {
        *self.closed.borrow_mut() = true;
    }
}

/// Serves one WebSocket client on a free local port: sends `frame` as one binary
/// message, then closes the socket if `close`. Returns the address.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn serve(frame: Vec<u8>, close: bool) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}/ws", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        socket
            .send(tungstenite::Message::Binary(frame.into()))
            .unwrap();
        if close {
            socket.close(None).unwrap();
        }
        while socket.read().is_ok() {}
    });
    address
}

/// What a [`Recorded`] store was given, as owned values.
#[derive(Debug, PartialEq)]
pub(crate) enum Got {
    Sample {
        source: String,
        timestamp: u64,
        path: String,
        value: proto::Data,
    },
    Samples {
        source: String,
        path: String,
        times: proto::SampleTimes,
        values: Vec<proto::Data>,
    },
    Latest {
        source: String,
        timestamp: u64,
        path: String,
        value: proto::Data,
    },
    Log {
        source: String,
        timestamp: u64,
        path: String,
        level: u8,
        message: String,
    },
    Metadata {
        source: String,
        metadata: proto::TraceMetadata,
    },
    Actions {
        source: String,
        actions: Vec<proto::ActionDescriptor>,
    },
    Clock {
        source: String,
        clock: Option<TimeBase>,
    },
}

/// A store that is not the in-memory one: it keeps what it is given as owned values and
/// forwards everything to a [`MemoryStore`], as the store of an application would, and
/// notes the queries it is asked.
#[derive(Default)]
pub(crate) struct Recorded {
    pub(crate) got: Vec<Got>,
    pub(crate) memory: MemoryStore,
    pub(crate) asked: RefCell<Vec<Asked>>,
}

/// What a [`Recorded`] store was asked for.
#[derive(Debug, PartialEq)]
pub(crate) enum Asked {
    Buckets((u64, u64), Every, Vec<Agg>),
    At(u64, Pick),
    Raw((u64, u64), usize),
    Other,
}

impl Ingest for Recorded {
    fn ingest(&mut self, source: &str, input: Input<'_>) {
        let source_name = source.to_owned();
        self.got.push(match input {
            Input::Sample {
                timestamp,
                path,
                value,
            } => Got::Sample {
                source: source_name,
                timestamp,
                path: path.to_owned(),
                value: value.to_data(),
            },
            Input::Samples {
                path,
                times,
                values,
            } => Got::Samples {
                source: source_name,
                path: path.to_owned(),
                times: match times {
                    Times::Period { timestamp, period } => {
                        proto::SampleTimes::Period { timestamp, period }
                    }
                    Times::Each(list) => proto::SampleTimes::Each(list.to_vec()),
                },
                values: values.iter().map(|value| value.to_data()).collect(),
            },
            Input::Latest {
                timestamp,
                path,
                value,
            } => Got::Latest {
                source: source_name,
                timestamp,
                path: path.to_owned(),
                value: value.to_data(),
            },
            Input::Log {
                timestamp,
                path,
                level,
                message,
            } => Got::Log {
                source: source_name,
                timestamp,
                path: path.to_owned(),
                level,
                message: message.to_owned(),
            },
            Input::Metadata(metadata) => Got::Metadata {
                source: source_name,
                metadata: metadata.clone(),
            },
            Input::Actions(actions) => Got::Actions {
                source: source_name,
                actions: actions.to_vec(),
            },
            Input::Clock(clock) => Got::Clock {
                source: source_name,
                clock,
            },
        });
        self.memory.ingest(source, input);
    }
    fn clear(&mut self) {
        self.memory.clear();
    }
    fn reset(&mut self) {
        self.memory.reset();
    }
    fn take_notices(&mut self) -> Vec<(Level, String)> {
        self.memory.take_notices()
    }
}

impl Store for Recorded {
    fn paths_version(&self) -> crate::store::Version {
        self.memory.paths_version()
    }
    fn samples_version(&self) -> crate::store::Version {
        self.memory.samples_version()
    }
    fn pending(&self) -> bool {
        self.memory.pending()
    }
    fn origin(&self) -> Option<u64> {
        self.memory.origin()
    }
    fn time_base(&self) -> Option<TimeBase> {
        self.memory.time_base()
    }
    fn time_span(&self) -> Option<(u64, u64)> {
        self.memory.time_span()
    }
    fn activity(&self, start: u64, step: u64, bins: usize) -> Vec<crate::store::Activity> {
        self.memory.activity(start, step, bins)
    }
    fn all_traces(&self) -> Box<dyn Iterator<Item = Trace<'_>> + '_> {
        self.memory.all_traces()
    }
    fn kinds(&self) -> u64 {
        self.memory.kinds()
    }
    fn trace(&self, path: &str) -> Option<Trace<'_>> {
        self.memory.trace(path)
    }
    fn query(&self, query: &Query<'_>) -> Loaded<Option<Answer>> {
        self.asked.borrow_mut().push(match query.select {
            Select::Buckets { every, aggs, .. } => Asked::Buckets(query.range, every, aggs.into()),
            Select::At { time, pick } => Asked::At(time, pick),
            Select::Raw { limit } => Asked::Raw(query.range, limit),
            _ => Asked::Other,
        });
        self.memory.query(query)
    }
    fn field_paths<'a>(&'a self, path: &str) -> Box<dyn Iterator<Item = &'a str> + 'a> {
        self.memory.field_paths(path)
    }
    fn metadata(&self, path: &str) -> Option<&proto::TraceMetadata> {
        self.memory.metadata(path)
    }
    fn unit(&self, path: &str) -> Option<&str> {
        self.memory.unit(path)
    }
    fn description(&self, path: &str) -> Option<&str> {
        self.memory.description(path)
    }
    fn labels(&self, path: &str) -> Option<&Labels> {
        self.memory.labels(path)
    }
    fn expected(&self, path: &str) -> Option<(f64, f64)> {
        self.memory.expected(path)
    }
    fn logs_in(&self, range: Option<(u64, u64)>) -> Loaded<&Logs> {
        self.memory.logs_in(range)
    }
    fn announced_actions(&self) -> &Actions {
        self.memory.announced_actions()
    }
    fn readback(&self, readback: &str) -> Option<(Trace<'_>, crate::store::Sample)> {
        self.memory.readback(readback)
    }
    fn readback_samples(&self, readback: Option<&str>) -> usize {
        self.memory.readback_samples(readback)
    }
}
