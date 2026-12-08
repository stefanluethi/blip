//! Helpers of the tests of the store and the views: samples into [`Traces`], and typed
//! messages into a [`MemoryStore`], with the same inputs and answer as the byte entry of
//! the parser gives.

use crate::proto;

use super::ingest::Ingest;
use super::protocol::Parser;
use super::said::Said;
use super::source::{Inbox, Source};
use super::traces::Traces;
use super::{Level, MemoryStore, said};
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
