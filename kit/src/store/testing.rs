//! Helpers of the tests of the store, the views and the applications: the messages of
//! the protocol, and a WebSocket server in place of an outpost or a target. For the
//! tests of the library only: samples into `Traces`, typed messages into a
//! `MemoryStore`, with the same inputs and answer as the byte entry of the parser
//! gives, and a store that records what it is given and asked.

use crate::proto;

#[cfg(test)]
use super::{
    Every, Input, Level, M4, MemoryStore, Pick, Rows, Runs, Sample, Store, Times, Trace,
    actions::Actions, ingest::Ingest, logs::Logs, numbers::Labels, protocol::Parser, said,
    said::Said, source::Inbox, source::Source, time_base::TimeBase, traces::Traces,
};
#[cfg(test)]
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    net::{TcpListener, TcpStream},
    sync::Arc,
    sync::atomic::{AtomicUsize, Ordering},
};
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::WebSocket;

/// A sample of `value` at `path` and `t`.
pub fn sample(t: u64, path: &str, value: impl Into<proto::Data>) -> proto::Message {
    proto::Message::Sample(proto::Sample {
        timestamp: t,
        path: path.to_owned(),
        value: value.into(),
    })
}

/// A log record of `text` at `path`, `t` and `level`.
pub fn record(t: u64, path: &str, level: u8, text: &str) -> proto::Message {
    proto::Message::Log(proto::LogRecord {
        timestamp: t,
        path: path.to_owned(),
        level,
        message: text.to_owned(),
    })
}

/// A record value of the named `fields`.
pub fn fields(fields: &[(&str, proto::Data)]) -> proto::Data {
    let fields = fields
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.clone()));
    proto::Data::Record(fields.collect())
}

/// A Hello of protocol `version`, without a sender.
pub fn hello(version: u32, name: Option<&str>, clock: Option<proto::Clock>) -> proto::Hello {
    proto::Hello {
        version,
        name: name.map(str::to_owned),
        clock,
        sender: None,
    }
}

/// An enabled action at `path` that takes `params`, without a readback or a question.
pub fn action(path: &str, params: Vec<proto::Param>) -> proto::ActionDescriptor {
    proto::ActionDescriptor {
        path: path.to_owned(),
        description: String::new(),
        params,
        readback: None,
        confirm: false,
        enabled: true,
        disabled_reason: None,
    }
}

/// The frame of `message`, as an outpost sends it.
pub fn frame(message: &proto::Message) -> Vec<u8> {
    serde_cbor_2::to_vec(message).unwrap()
}

/// A block of `values` at `path` and `times`.
pub fn block(path: &str, values: Vec<proto::Data>, times: proto::SampleTimes) -> proto::Samples {
    proto::Samples {
        path: path.to_owned(),
        values,
        times,
    }
}

/// A WebSocket server in place of an outpost or a target.
#[cfg(not(target_arch = "wasm32"))]
pub struct FakeTarget {
    /// The address to connect to.
    pub url: String,
    /// The number of clients that connected.
    pub clients: Arc<AtomicUsize>,
}

#[cfg(not(target_arch = "wasm32"))]
impl FakeTarget {
    /// Serves at `address`, `host:port/path`, or at a free local port while that port is
    /// taken (port 0 always takes a free one). Runs `client` for each client that
    /// connects, on a thread of its own.
    pub fn serve(
        address: &str,
        client: impl Fn(&mut WebSocket<TcpStream>) + Send + Sync + 'static,
    ) -> Self {
        let (host, path) = address.split_once('/').expect("an address with a path");
        let listener = TcpListener::bind(host)
            .or_else(|_| TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let url = format!("ws://{}/{path}", listener.local_addr().unwrap());
        let clients = Arc::<AtomicUsize>::default();
        let (counted, client) = (clients.clone(), Arc::new(client));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                counted.fetch_add(1, Ordering::SeqCst);
                let client = client.clone();
                std::thread::spawn(move || {
                    if let Ok(mut socket) = tungstenite::accept(stream) {
                        client(&mut socket);
                    }
                });
            }
        });
        FakeTarget { url, clients }
    }

    /// A client that is sent `frames`, each as one binary message, then the close of the
    /// socket if `close`, and that is read until it leaves.
    pub fn frames(
        frames: &[Vec<u8>],
        close: bool,
    ) -> impl Fn(&mut WebSocket<TcpStream>) + Send + Sync + 'static {
        let frames = frames.to_vec();
        move |socket| {
            for frame in &frames {
                let message = tungstenite::Message::Binary(frame.clone().into());
                if socket.send(message).is_err() {
                    return;
                }
            }
            if close {
                socket.close(None).unwrap();
            }
            while socket.read().is_ok() {}
        }
    }
}

/// Appends a sample of `value` at `path` and `timestamp` to `traces`.
#[cfg(test)]
pub(crate) fn append(traces: &mut Traces, timestamp: u64, path: &str, value: proto::Data) {
    traces.append(&proto::Sample {
        timestamp,
        path: path.to_owned(),
        value,
    });
}

/// The `q` quantile of the ascending `sorted` as numpy's default: linear between the
/// values around `(n − 1)·q`, worked out directly to check the store against.
#[cfg(all(test, feature = "widgets"))]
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
#[cfg(test)]
pub(crate) fn receive(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
) -> Option<proto::ActionResult> {
    apply(store, source, message, true)
}

/// Hands `message` to `store` as while not recording: the samples are dropped.
#[cfg(test)]
pub(crate) fn receive_unrecorded(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
) -> Option<proto::ActionResult> {
    apply(store, source, message, false)
}

#[cfg(test)]
fn apply(
    store: &mut MemoryStore,
    source: &str,
    message: &proto::Message,
    recording: bool,
) -> Option<proto::ActionResult> {
    let mut result = None;
    Parser::default().message(message, recording, |said, _| {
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
#[cfg(test)]
pub(crate) enum Told {
    Opened,
    Frame(Vec<u8>),
    Message(proto::Message),
    Closed,
    Failed(String),
}

/// A source made in the test: tells what is queued for it and keeps what it was sent.
#[cfg(test)]
#[derive(Default, Clone)]
pub(crate) struct Scripted {
    events: Rc<RefCell<VecDeque<Told>>>,
    pub(crate) sent: Rc<RefCell<Vec<proto::Request>>>,
    pub(crate) closed: Rc<RefCell<bool>>,
}

#[cfg(test)]
impl Scripted {
    pub(crate) fn tell(&self, event: Told) {
        self.events.borrow_mut().push_back(event);
    }
}

#[cfg(test)]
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

/// What a [`Recorded`] store was given, as owned values.
#[cfg(test)]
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
/// notes the reads it is asked.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Recorded {
    pub(crate) got: Vec<Got>,
    pub(crate) memory: MemoryStore,
    pub(crate) asked: RefCell<Vec<Asked>>,
}

/// What a [`Recorded`] store was asked for.
#[cfg(test)]
#[derive(Debug, PartialEq)]
pub(crate) enum Asked {
    M4((u64, u64), Every),
    At(u64, Pick),
    Raw((u64, u64), usize),
    Scan((u64, u64)),
    Other,
}

#[cfg(test)]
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

#[cfg(test)]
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
    fn at(&self, path: &str, time: u64, pick: Pick) -> Option<Sample> {
        self.asked.borrow_mut().push(Asked::At(time, pick));
        self.memory.at(path, time, pick)
    }
    fn raw(&self, path: &str, range: (u64, u64), limit: usize) -> Option<Rows> {
        self.asked.borrow_mut().push(Asked::Raw(range, limit));
        self.memory.raw(path, range, limit)
    }
    fn runs(&self, path: &str, range: (u64, u64), min_width: u64, limit: usize) -> Option<Runs> {
        self.asked.borrow_mut().push(Asked::Other);
        self.memory.runs(path, range, min_width, limit)
    }
    fn m4(&self, path: &str, range: (u64, u64), every: Every) -> Option<M4> {
        self.asked.borrow_mut().push(Asked::M4(range, every));
        self.memory.m4(path, range, every)
    }
    fn scan(&self, path: &str, range: (u64, u64), visit: &mut dyn FnMut(&[u64], &[f64])) -> bool {
        self.asked.borrow_mut().push(Asked::Scan(range));
        self.memory.scan(path, range, visit)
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
    fn logs(&self, range: Option<(u64, u64)>) -> &Logs {
        self.memory.logs(range)
    }
    fn announced_actions(&self) -> &Actions {
        self.memory.announced_actions()
    }
    fn readback(&self, readback: &str) -> Option<(Trace<'_>, Sample)> {
        self.memory.readback(readback)
    }
    fn readback_samples(&self, readback: Option<&str>) -> usize {
        self.memory.readback_samples(readback)
    }
}
