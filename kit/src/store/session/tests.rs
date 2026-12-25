use super::*;
use crate::store::numbers::Number;
use crate::store::recording::{FileReader, read_file};
use crate::store::testing::{
    Got, Recorded, Scripted, Told, action, block, frame, hello, record, sample,
};
use crate::store::time_base::TimeBase;
use crate::store::value;
use crate::store::{Datum, Sample, Times};
use std::cell::RefCell;
use std::rc::Rc;

fn announce(path: &str) -> proto::Message {
    proto::Message::Actions(vec![action(path, vec![])])
}

#[test]
fn a_source_of_the_application_feeds_the_store() {
    // verifies REQ_LIB_SESSION, REQ_LIB_SOURCE, REQ_LIB_SOURCE_OWN
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    assert!(session.open_sources().is_empty());

    source.tell(Told::Opened);
    source.tell(Told::Message(sample(1_000, "rpm", 1.0)));
    source.tell(Told::Message(sample(2_000, "rpm", 2.0)));
    session.update(0.0);

    assert_eq!(session.open_sources(), HashSet::from(["sim".to_owned()]));
    assert_eq!(session.store.traces.times_of("rpm").len(), 2);
    assert!(session.invoker.connected.contains("sim"));
}

#[test]
fn a_frame_may_hold_several_messages() {
    // verifies REQ_LIB_SOURCE, REQ_PROTO_SEQUENCE
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    let mut bytes = frame(&sample(1_000, "a", 1.0));
    bytes.extend(frame(&sample(2_000, "b", 2.0)));
    source.tell(Told::Opened);
    source.tell(Told::Frame(bytes));
    session.update(0.0);
    assert!(session.store.traces.get("a").is_some());
    assert!(session.store.traces.get("b").is_some());
}

#[test]
fn invocations_go_to_the_source_that_announced_the_action() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_SESSION, REQ_LIB_SOURCE
    let source = Scripted::default();
    let other = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    session.add_source("other", other.clone());
    for source in [&source, &other] {
        source.tell(Told::Opened);
    }
    source.tell(Told::Message(announce("reset")));
    session.update(0.0);

    let action = crate::store::actions::ActionId::new("sim", "reset");
    session
        .invoker
        .invoke(&action, None, Default::default(), 0.0);
    session.send_invocations();
    assert_eq!(source.sent.borrow().len(), 1);
    assert!(other.sent.borrow().is_empty());

    // an action that is not announced is not sent
    let unknown = crate::store::actions::ActionId::new("sim", "unknown");
    session
        .invoker
        .invoke(&unknown, None, Default::default(), 0.0);
    session.send_invocations();
    assert_eq!(source.sent.borrow().len(), 1);
}

#[test]
fn a_source_that_ends_is_dropped_with_a_notice() {
    // verifies REQ_CONN_ERRORS, REQ_LIB_SOURCE
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Failed("unplugged".to_owned()));
    session.update(0.0);
    assert!(session.open_sources().is_empty());
    let notices = session.take_notices();
    assert_eq!(
        notices,
        [(
            Level::Error,
            "The connection to sim broke: unplugged".to_owned()
        )]
    );
    assert!(session.take_notices().is_empty());
}

#[test]
fn sources_of_the_same_name_are_told_apart() {
    // verifies REQ_LIB_SOURCE_SAME_NAME
    let (a, b, c) = (
        Scripted::default(),
        Scripted::default(),
        Scripted::default(),
    );
    let mut session = Session::recording_from_start();
    let id_a = session.add_source("t", a.clone());
    let id_b = session.add_source("t", b.clone());
    assert_ne!(id_a, id_b);
    session.set_label(id_a, "ws://a");
    session.set_label(id_b, "ws://b");
    a.tell(Told::Opened);
    a.tell(Told::Message(sample(1_000, "a", 1.0)));
    b.tell(Told::Opened);
    b.tell(Told::Message(sample(1_000, "b", 2.0)));
    let update = session.update(0.0);
    assert_eq!(
        update,
        Update {
            messages: 2,
            started_fresh: false
        }
    );
    assert_eq!(session.store.traces.times_of("a").len(), 1);
    assert_eq!(session.store.traces.times_of("b").len(), 1);
    assert_eq!(
        session.source_events(),
        [(id_a, SourceEvent::Opened), (id_b, SourceEvent::Opened)]
    );

    b.tell(Told::Failed("unplugged".to_owned()));
    a.tell(Told::Message(sample(2_000, "a", 3.0)));
    session.update(0.1);
    assert_eq!(
        session.source_events(),
        [(id_b, SourceEvent::Failed("unplugged".to_owned()))]
    );
    assert_eq!(
        session.take_notices(),
        [(
            Level::Error,
            "The connection to ws://b broke: unplugged".to_owned()
        )]
    );
    assert!(*b.closed.borrow());
    assert!(!*a.closed.borrow());
    assert_eq!(session.open_sources(), HashSet::from(["t".to_owned()]));
    assert_eq!(session.store.traces.times_of("a").len(), 2);

    session.add_source("t", c.clone());
    c.tell(Told::Opened);
    session.update(0.2);
    session.remove_source(id_a);
    assert!(*a.closed.borrow());
    assert!(!*c.closed.borrow());
    assert_eq!(session.open_sources(), HashSet::from(["t".to_owned()]));
    assert!(session.take_notices().is_empty());
    session.update(0.3);
    assert!(session.source_events().is_empty());
}

#[test]
fn the_notices_of_a_source_name_its_label() {
    // verifies REQ_CONN_ERRORS, REQ_LIB_SOURCE_SAME_NAME
    let (x, y, z) = (
        Scripted::default(),
        Scripted::default(),
        Scripted::default(),
    );
    let mut session = Session::default();
    let id_x = session.add_source("sim", x.clone());
    session.set_label(id_x, "ws://x");
    let id_y = session.add_source("sim", y.clone());
    session.set_label(id_y, "ws://y");
    session.add_source("sim", z.clone());
    x.tell(Told::Failed("refused".to_owned()));
    y.tell(Told::Opened);
    y.tell(Told::Closed);
    z.tell(Told::Opened);
    z.tell(Told::Failed("gone".to_owned()));
    session.update(0.0);
    assert_eq!(
        session.take_notices(),
        [
            (Level::Error, "Cannot connect to ws://x: refused".to_owned()),
            (Level::Error, "ws://y closed the connection".to_owned()),
            (Level::Error, "The connection to sim broke: gone".to_owned()),
        ]
    );
    session.set_label(id_x, "ws://other");
    session.remove_source(id_x);
    assert!(session.take_notices().is_empty());
}

#[test]
fn an_update_tells_the_messages_and_a_fresh_start() {
    // verifies REQ_CONN_WS
    let (first, second) = (Scripted::default(), Scripted::default());
    let mut session = Session::default();
    session.add_source("one", first.clone());
    session.add_source("two", second.clone());
    first.tell(Told::Opened);
    first.tell(Told::Message(sample(1_000, "a", 1.0)));
    first.tell(Told::Message(sample(2_000, "a", 2.0)));
    assert_eq!(
        session.update(0.0),
        Update {
            messages: 2,
            started_fresh: true
        }
    );
    first.tell(Told::Message(sample(3_000, "a", 3.0)));
    assert_eq!(
        session.update(0.1),
        Update {
            messages: 1,
            started_fresh: false
        }
    );
    second.tell(Told::Opened);
    assert!(!session.update(0.2).started_fresh);
    let mut bytes = frame(&sample(4_000, "a", 4.0));
    bytes.extend(frame(&sample(5_000, "a", 5.0)));
    second.tell(Told::Frame(bytes));
    assert_eq!(session.update(0.3).messages, 2);
}

#[test]
fn a_request_goes_to_the_source_that_announced_last() {
    // verifies REQ_LIB_SOURCE_ADDRESSEE, REQ_LIB_SOURCE_SAME_NAME
    use crate::store::actions::ActionId;
    let (a, b, c, d) = (
        Scripted::default(),
        Scripted::default(),
        Scripted::default(),
        Scripted::default(),
    );
    let mut session = Session::recording_from_start();
    session.add_source("t", a.clone());
    session.add_source("t", b.clone());
    a.tell(Told::Opened);
    b.tell(Told::Opened);
    a.tell(Told::Message(announce("reset")));
    session.update(0.0);
    let reset = ActionId::new("t", "reset");
    session
        .invoker
        .invoke(&reset, None, Default::default(), 0.0);
    session.send_invocations();
    assert_eq!((a.sent.borrow().len(), b.sent.borrow().len()), (1, 0));

    b.tell(Told::Message(announce("reset")));
    session.update(0.1);
    session
        .invoker
        .invoke(&reset, None, Default::default(), 0.1);
    session.send_invocations();
    assert_eq!((a.sent.borrow().len(), b.sent.borrow().len()), (1, 1));

    b.tell(Told::Failed("gone".to_owned()));
    session.update(0.2);
    session
        .invoker
        .invoke(&reset, None, Default::default(), 0.2);
    session.send_invocations();
    assert_eq!(a.sent.borrow().len(), 2);

    session.add_source("u", c.clone());
    session.add_source("u", d.clone());
    c.tell(Told::Opened);
    d.tell(Told::Opened);
    session.update(0.3);
    session.inbox("u", 0.3).message(&announce("go"));
    session
        .invoker
        .invoke(&ActionId::new("u", "go"), None, Default::default(), 0.3);
    session.send_invocations();
    assert_eq!((c.sent.borrow().len(), d.sent.borrow().len()), (1, 0));
}

#[test]
fn an_action_its_source_no_longer_announces_is_not_requested() {
    // verifies REQ_LIB_SOURCE_ADDRESSEE
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Message(announce("reset")));
    session.update(0.0);
    let reset = crate::store::actions::ActionId::new("sim", "reset");
    session
        .invoker
        .invoke(&reset, None, Default::default(), 0.0);
    assert_eq!(session.take_requests().len(), 1);

    // the invocation waits in the invoker while the source announces anew
    session
        .invoker
        .invoke(&reset, None, Default::default(), 0.1);
    source.tell(Told::Message(announce("start")));
    session.update(0.1);
    assert!(session.take_requests().is_empty());
}

#[test]
fn removing_a_source_closes_it() {
    // verifies REQ_LIB_SOURCE
    let source = Scripted::default();
    let mut session = Session::default();
    let id = session.add_source("sim", source.clone());
    session.remove_source(id);
    assert!(*source.closed.borrow());
}

#[test]
fn the_first_source_to_open_starts_afresh_unless_recording() {
    // verifies REQ_CONN_WS
    let mut session = Session::default();
    session.inbox("old", 0.0).message(&announce("reset"));
    assert!(!session.store.actions.is_empty());
    assert!(session.first_opened());
    assert!(session.store.actions.is_empty());

    session.recording = true;
    assert!(!session.first_opened());
}

#[test]
fn a_source_that_opens_after_the_last_one_ended_starts_afresh() {
    // verifies REQ_CONN_WS
    let first = Scripted::default();
    let second = Scripted::default();
    let mut session = Session::default();
    session.add_source("first", first.clone());
    session.add_source("second", second.clone());
    first.tell(Told::Opened);
    first.tell(Told::Message(announce("reset")));
    session.update(0.0);
    assert!(!session.store.actions.is_empty());

    // the first ends and the second opens in the same frame: none was open in between
    first.tell(Told::Closed);
    second.tell(Told::Opened);
    session.update(0.1);
    assert!(session.store.actions.is_empty());
    assert_eq!(session.open_sources(), HashSet::from(["second".to_owned()]));
    // a source that ended is closed before it is dropped
    assert!(*first.closed.borrow());
}

#[test]
fn a_source_of_the_application_delivers_traces_logs_and_actions() {
    // verifies REQ_LIB_SESSION, REQ_LIB_SOURCE, REQ_LIB_SOURCE_OWN
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Message(sample(1_000, "rpm", 1.0)));
    source.tell(Told::Message(record(
        2_000,
        "log/sim",
        proto::level::WARN,
        "hot",
    )));
    source.tell(Told::Message(announce("reset")));
    session.update(0.0);

    assert!(session.store.traces.get("rpm").is_some());
    let logs = session.store.logs.get("log/sim").expect("the log path");
    assert_eq!(logs.between(0, u64::MAX).len(), 1);
    assert!(session.store.actions.announced("sim", "reset").is_some());
}

#[test]
fn the_progress_and_the_answer_of_an_invocation_are_readable() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_SESSION
    use crate::store::actions::{ActionId, Outcome};
    let source = Scripted::default();
    let mut session = Session::recording_from_start();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Message(announce("reset")));
    session.update(0.0);

    // invoked from anywhere in the application, with no action widget shown
    let action = ActionId::new("sim", "reset");
    session
        .invoker
        .invoke(&action, None, Default::default(), 0.0);
    assert_eq!(
        session.invoker.outcome(&action, 0.0),
        Some(&Outcome::Pending)
    );
    session.send_invocations();
    let sent = source.sent.borrow().clone();
    let [proto::Request::Invoke(invocation)] = sent.as_slice() else {
        panic!("one invocation, got {sent:?}");
    };

    // the answer of the source ends the wait
    source.tell(Told::Message(proto::Message::ActionResult(
        proto::ActionResult {
            id: invocation.id,
            result: Err("jammed".to_owned()),
        },
    )));
    session.update(0.1);
    let outcome = session.invoker.outcome(&action, 0.1).expect("an outcome");
    assert_ne!(outcome, &Outcome::Pending);
    assert!(format!("{outcome:?}").contains("jammed"), "{outcome:?}");
}

#[test]
fn typed_calls_reach_the_store_and_the_recording() {
    // verifies REQ_LIB_INGEST_LATEST, REQ_LIB_SESSION, REQ_LIB_SOURCE
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.sample(1, "a", 3.2);
    inbox.samples(
        "b",
        Times::Period {
            timestamp: 2,
            period: 1,
        },
        [1u64, 2],
    );
    inbox.log(3, "", 2, "hi");
    assert_eq!(inbox.finish().messages, 3);
    assert_eq!(session.store.traces.times_of("a").len(), 1);
    assert_eq!(session.store.traces.times_of("b").len(), 2);
    assert_eq!(session.store.logs.entries().count(), 1);
    assert_eq!(session.recorder.messages(), 3);

    let mut session = Session::default();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.actions(&[proto::ActionDescriptor {
        readback: Some("a".to_owned()),
        ..action("set", vec![])
    }]);
    inbox.sample(1, "a", 3.2);
    assert!(session.store.traces.get("a").is_none());
    assert!(session.store.readback("a").is_some());
    assert_eq!(session.recorder.messages(), 0);
}

#[test]
fn a_block_that_does_not_fit_is_cut_to_its_rows() {
    // verifies REQ_LIB_SOURCE
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.samples("a", Times::Each(&[1, 2, 3]), [1.0, 2.0]);
    inbox.samples("b", Times::Each(&[1]), [1.0, 2.0]);
    assert_eq!(session.store.traces.times_of("a").len(), 2);
    assert_eq!(session.store.traces.times_of("b").len(), 1);
}

#[test]
fn a_block_of_endless_values_ends_with_its_timestamps() {
    // verifies REQ_LIB_SOURCE
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.samples("adc", Times::Each(&[10, 20]), std::iter::repeat(1.5));
    let trace = session.store.traces.get("adc").expect("adc");
    assert_eq!(trace.timestamps.len(), 2);
    assert_eq!(trace.timestamps[0], 10);
    assert_eq!(trace.timestamps[1], 20);
}

#[test]
fn an_ended_inbox_ignores_calls_and_frames_count() {
    // verifies REQ_LIB_SOURCE
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.hello(&proto::Hello::default());
    inbox.sample(1, "a", 1.0);
    inbox.closed();
    inbox.sample(2, "a", 2.0);
    inbox.failed("late");
    let polled = inbox.finish();
    assert_eq!(polled.messages, 2);
    assert_eq!(
        polled.events,
        [
            SourceEvent::Hello(proto::Hello::default()),
            SourceEvent::Closed
        ]
    );
    assert_eq!(session.store.traces.times_of("a").len(), 1);
}

/// A source that hands over typed data of every kind on its first poll, and answers
/// each invocation sent to it on a later one.
struct Typed {
    sent: Rc<RefCell<Vec<proto::Request>>>,
    polls: usize,
    answered: usize,
}

impl Source for Typed {
    fn poll(&mut self, inbox: &mut Inbox<'_>) {
        self.polls += 1;
        if self.polls == 1 {
            inbox.opened();
            inbox.hello(&hello(1, Some("app"), Some(proto::Clock::Boot)));
            inbox.metadata(&proto::TraceMetadata {
                path: "float".to_owned(),
                unit: "V".to_owned(),
                ..Default::default()
            });
            inbox.actions(&[action("reset", vec![])]);
            inbox.sample(1, "none", None::<f64>);
            inbox.sample(2, "int", -3i64);
            inbox.sample(3, "float", 2.5);
            inbox.sample(4, "bool", true);
            inbox.sample(5, "text", "on");
            inbox.sample(6, "array", [1.0, 2.0]);
            inbox.sample(7, "matrix", [Some([1.0, 2.0]), None, Some([3.0, 4.0])]);
            inbox.sample(
                8,
                "record",
                value::record(|r| {
                    r.field("t", 21.5);
                    r.field(
                        "pos",
                        value::record(|p| {
                            p.field("x", 1.0);
                            p.field("y", 2.0);
                        }),
                    );
                }),
            );
            inbox.sample(9, "strings", ["a", "b"]);
            inbox.samples(
                "adc",
                Times::Period {
                    timestamp: 10,
                    period: 5,
                },
                [1u64, 2, 3],
            );
            inbox.samples("flags", Times::Each(&[20, 21]), [true, false]);
            inbox.log(30, "motor", proto::level::WARN, "hot");
            inbox.log(31, "", proto::level::INFO, "up");
        }
        let sent = self.sent.borrow();
        for request in &sent[self.answered..] {
            let proto::Request::Invoke(invocation) = request;
            inbox.action_result(&proto::ActionResult {
                id: invocation.id,
                result: Ok(()),
            });
        }
        self.answered = sent.len();
    }

    fn send(&mut self, request: &proto::Request) {
        self.sent.borrow_mut().push(request.clone());
    }

    fn close(&mut self) {}
}

#[test]
fn a_store_of_the_application_takes_typed_data() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_INGEST_TYPED, REQ_LIB_SESSION, REQ_LIB_SOURCE
    use crate::store::actions::{ActionId, Outcome};
    use proto::Data::{Array, Bool, Float, Int, Null, Record, String as Text, Uint};
    let sent = Rc::new(RefCell::new(Vec::new()));
    let mut session = Session::new(Recorded::default());
    session.recording = true;
    session.add_source(
        "app",
        Typed {
            sent: sent.clone(),
            polls: 0,
            answered: 0,
        },
    );
    session.update(0.0);

    let app = || "app".to_owned();
    let sample = |timestamp: u64, path: &str, value: proto::Data| Got::Sample {
        source: app(),
        timestamp,
        path: path.to_owned(),
        value,
    };
    let expected = vec![
        Got::Clock {
            source: app(),
            clock: Some(TimeBase::SinceBoot),
        },
        Got::Metadata {
            source: app(),
            metadata: proto::TraceMetadata {
                path: "float".to_owned(),
                unit: "V".to_owned(),
                ..Default::default()
            },
        },
        Got::Actions {
            source: app(),
            actions: vec![action("reset", vec![])],
        },
        sample(1, "none", Null),
        sample(2, "int", Int(-3)),
        sample(3, "float", Float(2.5)),
        sample(4, "bool", Bool(true)),
        sample(5, "text", Text("on".to_owned())),
        sample(6, "array", Array(vec![Float(1.0), Float(2.0)])),
        sample(
            7,
            "matrix",
            Array(vec![
                Array(vec![Float(1.0), Float(2.0)]),
                Null,
                Array(vec![Float(3.0), Float(4.0)]),
            ]),
        ),
        sample(
            8,
            "record",
            Record(vec![
                ("t".to_owned(), Float(21.5)),
                (
                    "pos".to_owned(),
                    Record(vec![
                        ("x".to_owned(), Float(1.0)),
                        ("y".to_owned(), Float(2.0)),
                    ]),
                ),
            ]),
        ),
        sample(
            9,
            "strings",
            Array(vec![Text("a".to_owned()), Text("b".to_owned())]),
        ),
        Got::Samples {
            source: app(),
            path: "adc".to_owned(),
            times: proto::SampleTimes::Period {
                timestamp: 10,
                period: 5,
            },
            values: vec![Uint(1), Uint(2), Uint(3)],
        },
        Got::Samples {
            source: app(),
            path: "flags".to_owned(),
            times: proto::SampleTimes::Each(vec![20, 21]),
            values: vec![Bool(true), Bool(false)],
        },
        Got::Log {
            source: app(),
            timestamp: 30,
            path: "motor".to_owned(),
            level: 3,
            message: "hot".to_owned(),
        },
        Got::Log {
            source: app(),
            timestamp: 31,
            path: String::new(),
            level: 2,
            message: "up".to_owned(),
        },
    ];
    assert_eq!(session.store.got, expected);
    assert_eq!(session.recorder.messages(), 16);
    assert_eq!(session.store.unit("float"), Some("V"));
    let sample = Sample {
        time: 3,
        value: Datum::Number(Number::Float(2.5)),
    };
    let rows = session.store.raw("float", (0, u64::MAX), 10);
    let rows = rows.expect("the float trace");
    assert_eq!(rows.samples, [sample]);
    assert_eq!(
        session.store.trace("float").unwrap().range,
        Some((2.5, 2.5))
    );

    let reset = ActionId::new("app", "reset");
    session.invoker.invoke(&reset, None, vec![], 0.0);
    session.send_invocations();
    session.update(0.1);
    assert_eq!(
        session.invoker.outcome(&reset, 0.1),
        Some(&Outcome::Accepted(0.1))
    );
    assert_eq!(session.recorder.messages(), 17);
    assert_eq!(session.store.got, expected, "the answer reaches no store");
}

/// Every kind of message, as typed data and as the bytes of the protocol, with the source
/// it comes from. Part A announces; part B comes after the invocations.
type Agreed = Vec<(&'static str, proto::Message, Vec<u8>)>;

fn agreement_messages() -> (Agreed, usize) {
    use proto::Data::{Array, Bool, Float, Int, Null, Record, String as Text, Uint};
    #[derive(serde::Serialize)]
    enum Old {
        Value(proto::Sample),
        ValueMetadata { path: String, unit: String },
    }
    fn same(
        source: &'static str,
        typed: proto::Message,
    ) -> (&'static str, proto::Message, Vec<u8>) {
        let bytes = serde_cbor_2::to_vec(&typed).expect("bytes");
        (source, typed, bytes)
    }
    let mut list = vec![
        same(
            "a",
            proto::Message::Hello(proto::Hello {
                sender: Some("sonde 1.2".to_owned()),
                ..hello(1, Some("rig"), Some(proto::Clock::Boot))
            }),
        ),
        same(
            "a",
            proto::Message::TraceMetadata(proto::TraceMetadata {
                path: "motor/rpm".to_owned(),
                unit: "rpm".to_owned(),
                description: "Speed".to_owned(),
                labels: [(0, "off".to_owned()), (1, "on".to_owned())].into(),
                range: Some(proto::ExpectedRange {
                    min: 0.0,
                    max: 100.0,
                }),
            }),
        ),
        same(
            "a",
            proto::Message::TraceMetadata(proto::TraceMetadata {
                path: "motor/state".to_owned(),
                ..Default::default()
            }),
        ),
        same(
            "a",
            proto::Message::Actions(vec![
                proto::ActionDescriptor {
                    readback: Some("motor/rpm".to_owned()),
                    ..action(
                        "reset",
                        vec![proto::Param {
                            name: "rpm".to_owned(),
                            kind: proto::ParamKind::Float {
                                min: Some(0.0),
                                max: None,
                                step: None,
                            },
                            unit: "rpm".to_owned(),
                            default: Some(Float(1.0)),
                        }],
                    )
                },
                action("stop", vec![]),
            ]),
        ),
    ];
    let part_a = list.len();
    let samples = [
        (20, "null", Null),
        (21, "uint", Uint(7)),
        (22, "int", Int(-7)),
        (23, "float", Float(0.1)),
        (24, "bool", Bool(true)),
        (25, "text", Text("on".to_owned())),
        (26, "array", Array(vec![Float(1.0), Null, Float(3.0)])),
        (
            27,
            "matrix",
            Array(vec![
                Array(vec![Float(1.0), Float(2.0)]),
                Null,
                Array(vec![Float(3.0), Float(4.0)]),
            ]),
        ),
        (
            28,
            "record",
            Record(vec![
                ("t".to_owned(), Float(21.5)),
                (
                    "acc".to_owned(),
                    Record(vec![
                        ("x".to_owned(), Float(0.5)),
                        ("y".to_owned(), Int(-1)),
                    ]),
                ),
                ("mode".to_owned(), Text("run".to_owned())),
            ]),
        ),
        (
            29,
            "strings",
            Array(vec![Text("a".to_owned()), Text("b".to_owned())]),
        ),
        (
            30,
            "records",
            Array(vec![
                Record(vec![("a".to_owned(), Uint(1))]),
                Record(vec![("a".to_owned(), Uint(2))]),
            ]),
        ),
    ];
    list.push(same(
        "a",
        proto::Message::ActionResult(proto::ActionResult {
            id: 0,
            result: Ok(()),
        }),
    ));
    list.push(same(
        "a",
        proto::Message::ActionResult(proto::ActionResult {
            id: 1,
            result: Err("jammed".to_owned()),
        }),
    ));
    list.push(same("a", record(10, "motor", proto::level::WARN, "hot")));
    list.push(same("a", record(11, "", proto::level::INFO, "up")));
    for (timestamp, path, value) in samples {
        list.push(same("a", sample(timestamp, path, value)));
    }
    list.push(same(
        "a",
        proto::Message::Samples(block(
            "adc",
            vec![Uint(1), Uint(2), Uint(3)],
            proto::SampleTimes::Period {
                timestamp: 40,
                period: 5,
            },
        )),
    ));
    list.push(same(
        "a",
        proto::Message::Samples(block(
            "flags",
            vec![Bool(true), Bool(false)],
            proto::SampleTimes::Each(vec![50, 52]),
        )),
    ));
    let old = proto::Sample {
        timestamp: 60,
        path: "old".to_owned(),
        value: Float(1.5),
    };
    let bytes = serde_cbor_2::to_vec(&Old::Value(old.clone())).expect("bytes");
    list.push(("a", proto::Message::Sample(old), bytes));
    let bytes = serde_cbor_2::to_vec(&Old::ValueMetadata {
        path: "old".to_owned(),
        unit: "V".to_owned(),
    })
    .expect("bytes");
    list.push((
        "a",
        proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "old".to_owned(),
            unit: "V".to_owned(),
            ..Default::default()
        }),
        bytes,
    ));
    list.push(same(
        "b",
        proto::Message::Hello(hello(1, None, Some(proto::Clock::Epoch))),
    ));
    list.push(same("c", proto::Message::Hello(hello(1, None, None))));
    (list, part_a)
}

/// What a session holds after the messages: what its store got, the outcomes of the two
/// invocations, the notices, and the recording.
use crate::store::actions::Outcome;

struct Held {
    got: Vec<Got>,
    outcomes: (Option<Outcome>, Option<Outcome>),
    notices: Vec<(Level, String)>,
    file: Vec<u8>,
    cleared: Vec<u8>,
    session: Session<Recorded>,
}

fn hold(recording: bool, typed: bool) -> Held {
    use crate::store::actions::ActionId;
    let (list, part_a) = agreement_messages();
    let mut session = Session::new(Recorded::default());
    session.recording = recording;
    let feed =
        |session: &mut Session<Recorded>, messages: &[(&str, proto::Message, Vec<u8>)], now| {
            for (source, message, bytes) in messages {
                let mut inbox = session.inbox(source, now);
                if typed {
                    inbox.message(message);
                } else {
                    inbox.frame(bytes);
                }
                inbox.finish();
            }
        };
    feed(&mut session, &list[..part_a], 0.0);
    session
        .invoker
        .invoke(&ActionId::new("a", "reset"), None, vec![], 0.0);
    session
        .invoker
        .invoke(&ActionId::new("a", "stop"), None, vec![], 0.0);
    feed(&mut session, &list[part_a..], 1.0);
    let outcomes = (
        session
            .invoker
            .outcome(&ActionId::new("a", "reset"), 1.0)
            .cloned(),
        session
            .invoker
            .outcome(&ActionId::new("a", "stop"), 1.0)
            .cloned(),
    );
    let notices = session.take_notices();
    let file = session.recorder.to_file();
    session.clear_data();
    let cleared = session.recorder.to_file();
    let got = std::mem::take(&mut session.store.got);
    Held {
        got,
        outcomes,
        notices,
        file,
        cleared,
        session,
    }
}

/// What a store takes from the recording `file`, opened.
fn opened(file: &[u8]) -> Vec<Got> {
    let mut store = Recorded::default();
    let mut reader = FileReader::new(file.to_vec()).expect("a recording");
    while !reader.read(|| true, &mut store) {}
    store.got
}

#[test]
fn the_parser_and_the_typed_way_agree() {
    // verifies REQ_LIB_INGEST_LATEST, REQ_LIB_INGEST_SAME
    use proto::Data::{Bool, Uint};
    for recording in [true, false] {
        let typed = hold(recording, true);
        let bytes = hold(recording, false);
        assert_eq!(typed.got, bytes.got, "the store, recording {recording}");
        assert_eq!(
            typed.outcomes, bytes.outcomes,
            "the invoker, recording {recording}"
        );
        assert_eq!(
            typed.outcomes,
            (
                Some(Outcome::Accepted(1.0)),
                Some(Outcome::Rejected("jammed".to_owned()))
            )
        );
        assert_eq!(
            typed.notices, bytes.notices,
            "the notices, recording {recording}"
        );
        // the bytes are recorded as received, the typed data as messages: opened, the
        // two recordings give the same
        assert_eq!(
            opened(&typed.file),
            opened(&bytes.file),
            "the recording, recording {recording}"
        );
        assert_eq!(
            opened(&typed.cleared),
            opened(&bytes.cleared),
            "the recording after clearing, recording {recording}"
        );
        assert_eq!(
            typed.session.recorder.messages(),
            bytes.session.recorder.messages()
        );

        let kept = |got: &Vec<Got>| {
            got.iter()
                .filter(|got| {
                    matches!(
                        got,
                        Got::Sample { .. } | Got::Samples { .. } | Got::Log { .. }
                    )
                })
                .count()
        };
        let latest = typed
            .got
            .iter()
            .filter(|got| matches!(got, Got::Latest { .. }))
            .count();
        if recording {
            assert_eq!(latest, 0);
            assert_eq!(kept(&typed.got), 11 + 1 + 2 + 2);
            assert_eq!(kept(&opened(&typed.file)), 11 + 1 + 2 + 2);
        } else {
            assert_eq!(kept(&typed.got), 0, "only the latest values are kept");
            // each sample, with the old name, and the last row of each block
            assert_eq!(latest, 11 + 1 + 2);
            let last = |timestamp: u64, path: &str, value| Got::Latest {
                source: "a".to_owned(),
                timestamp,
                path: path.to_owned(),
                value,
            };
            assert!(typed.got.contains(&last(50, "adc", Uint(3))));
            assert!(typed.got.contains(&last(52, "flags", Bool(false))));
        }
    }
}

/// A block with both a period and timestamps, written by hand: the parser refuses it.
fn malformed_block() -> Vec<u8> {
    let mut both = vec![0xa1, 0x67];
    both.extend(b"Samples");
    both.extend([0xa5, 0x64]);
    both.extend(b"path");
    both.push(0x63);
    both.extend(b"bad");
    both.push(0x66);
    both.extend(b"values");
    both.extend([0x81, 0x01, 0x69]);
    both.extend(b"timestamp");
    both.extend([0x01, 0x66]);
    both.extend(b"period");
    both.extend([0x01, 0x6a]);
    both.extend(b"timestamps");
    both.extend([0x81, 0x01]);
    both
}

/// The last value of a readback as the widgets show it.
fn readback_value(store: &impl Store, path: &str) -> Option<String> {
    let (_, sample) = store.readback(path)?;
    let format = crate::store::numbers::DisplayFormat::Default;
    Some(sample.value.format(&[], 4, None, format, None))
}

/// A source that hands over the same data as bytes or as typed calls.
struct Feeder {
    bytes: bool,
    polls: usize,
}

impl Source for Feeder {
    fn poll(&mut self, inbox: &mut Inbox<'_>) {
        use proto::Data::{String as Text, Uint};
        self.polls += 1;
        if self.polls == 1 {
            inbox.opened();
            let actions = [
                proto::ActionDescriptor {
                    readback: Some("rpm".to_owned()),
                    ..action("set_rpm", vec![])
                },
                proto::ActionDescriptor {
                    readback: Some("adc".to_owned()),
                    ..action("set_adc", vec![])
                },
                proto::ActionDescriptor {
                    readback: Some("level".to_owned()),
                    ..action("set_level", vec![])
                },
            ];
            let unit = proto::TraceMetadata {
                path: "rpm".to_owned(),
                unit: "rpm".to_owned(),
                ..Default::default()
            };
            if self.bytes {
                let block = proto::Message::Samples(block(
                    "adc",
                    vec![Uint(1), Uint(2), Uint(3)],
                    proto::SampleTimes::Each(vec![4, 5, 6]),
                ));
                for message in [
                    sample(1, "level", Text("INFO".to_owned())),
                    proto::Message::TraceMetadata(unit),
                    proto::Message::Actions(actions.to_vec()),
                    sample(2, "rpm", Uint(5)),
                    sample(3, "rpm", Uint(7)),
                    block,
                    record(7, "motor", proto::level::WARN, "hot"),
                ] {
                    inbox.frame(&frame(&message));
                }
            } else {
                inbox.sample(1, "level", "INFO");
                inbox.metadata(&unit);
                inbox.actions(&actions);
                inbox.sample(2, "rpm", 5u64);
                inbox.sample(3, "rpm", 7u64);
                inbox.samples("adc", Times::Each(&[4, 5, 6]), [1u64, 2, 3]);
                inbox.log(7, "motor", proto::level::WARN, "hot");
            }
        } else if self.polls == 2 {
            // the answer to an invocation made once the source opened
            let answer = proto::ActionResult {
                id: 0,
                result: Ok(()),
            };
            if self.bytes {
                inbox.frame(&frame(&proto::Message::ActionResult(answer)));
            } else {
                inbox.action_result(&answer);
            }
        } else if self.bytes {
            inbox.frame(&frame(&sample(10, "rpm", Uint(9))));
        } else {
            inbox.sample(10, "rpm", 9u64);
        }
    }

    fn send(&mut self, _request: &proto::Request) {}

    fn close(&mut self) {}
}

#[test]
fn samples_are_not_kept_while_not_recording_but_the_latest_value_is() {
    // verifies REQ_FILE_REENCODE, REQ_LIB_INGEST_LATEST, REQ_LIB_SESSION, REQ_VIS_PLAYBACK
    use crate::store::actions::{ActionId, Outcome};
    for bytes in [true, false] {
        let mut session = Session::default();
        session.add_source("feeder", Feeder { bytes, polls: 0 });
        session.update(0.0);
        // the answer goes to the invoker, as the session routes it
        let action = ActionId::new("feeder", "x");
        session.invoker.invoke(&action, None, vec![], 0.0);
        session.update(0.0);
        let answered = session.invoker.outcome(&action, 0.0);
        assert_eq!(answered, Some(&Outcome::Accepted(0.0)), "bytes {bytes}");
        let store = &session.store;
        assert!(!store.has_samples(), "bytes {bytes}");
        assert_eq!(store.time_span(), None, "bytes {bytes}");
        assert_eq!(store.logs.paths().next(), None, "bytes {bytes}");
        assert_eq!(readback_value(store, "rpm").as_deref(), Some("7"));
        assert_eq!(store.readback_samples(Some("rpm")), 2, "bytes {bytes}");
        assert_eq!(readback_value(store, "adc").as_deref(), Some("3"));
        assert_eq!(store.readback_samples(Some("adc")), 1, "bytes {bytes}");
        // arrived before its path became a readback
        assert_eq!(readback_value(store, "level").as_deref(), Some("INFO"));
        assert_eq!(session.recorder.messages(), 0, "bytes {bytes}");

        // a recording starts only while connected, with the kept unit and actions
        assert!(!session.set_recording(true, false), "bytes {bytes}");
        assert!(!session.recording, "bytes {bytes}");
        assert!(session.set_recording(true, true));
        assert_eq!(session.recorder.messages(), 2, "bytes {bytes}");
        session.update(0.1);
        let rpm = session.store.traces.get("rpm").expect("rpm");
        assert_eq!(rpm.timestamps.len(), 1, "bytes {bytes}");
        assert_eq!(rpm.timestamps[0], 10, "bytes {bytes}");
        assert_eq!(session.store.traces.unit("rpm"), Some("rpm"));
        assert_eq!(session.recorder.messages(), 3, "bytes {bytes}");
    }
}

#[test]
fn what_arrives_live_is_recorded_without_loss() {
    // verifies REQ_FILE_REENCODE, REQ_FILE_UNREADABLE
    use proto::Data::{Array, Float, String as Text, Uint};
    /// Messages as other senders write them: with the old names, or a field blip does
    /// not know.
    #[derive(serde::Serialize)]
    enum Old {
        Value(proto::Sample),
        ValueMetadata {
            path: String,
            unit: String,
        },
        Sample {
            timestamp: u64,
            path: String,
            quality: u8,
            value: u64,
        },
    }
    #[derive(serde::Serialize)]
    struct Header {
        format: String,
        version: u32,
    }
    let metadata = |unit: &str| proto::TraceMetadata {
        path: "app/temp".to_owned(),
        unit: unit.to_owned(),
        ..Default::default()
    };
    let hello = hello(1, Some("rig"), Some(proto::Clock::Boot));
    let adc = proto::Message::Samples(block(
        "adc",
        vec![Uint(1), Uint(2), Uint(3)],
        proto::SampleTimes::Period {
            timestamp: 40,
            period: 5,
        },
    ));
    let flags = proto::Message::Samples(block(
        "flags",
        vec![proto::Data::Bool(true), proto::Data::Bool(false)],
        proto::SampleTimes::Each(vec![50, 52]),
    ));
    let strings = sample(
        6,
        "strings",
        Array(vec![Text("a".into()), Text("b".into())]),
    );
    let records = proto::Data::Array(vec![
        proto::Data::Record(vec![("a".to_owned(), Uint(1))]),
        proto::Data::Record(vec![("a".to_owned(), Uint(2))]),
    ]);
    let old_sample = proto::Sample {
        timestamp: 9,
        path: "old".to_owned(),
        value: Float(1.5),
    };
    let old_value = serde_cbor_2::to_vec(&Old::Value(old_sample.clone())).expect("bytes");
    let old_metadata = serde_cbor_2::to_vec(&Old::ValueMetadata {
        path: "old".to_owned(),
        unit: "V".to_owned(),
    })
    .expect("bytes");
    let old_as_metadata = proto::TraceMetadata {
        path: "old".to_owned(),
        unit: "V".to_owned(),
        ..Default::default()
    };
    // the value 5 in eight bytes, its last field
    let mut unknown = serde_cbor_2::to_vec(&Old::Sample {
        timestamp: 12,
        path: "rpm".to_owned(),
        quality: 2,
        value: 5,
    })
    .expect("bytes");
    assert_eq!(unknown.pop(), Some(5));
    unknown.extend([0x1b, 0, 0, 0, 0, 0, 0, 0, 5]);
    let future = vec![0xa1, 0x66, b'F', b'u', b't', b'u', b'r', b'e', 0x01];
    let malformed = malformed_block();
    let result = proto::ActionResult {
        id: 9,
        result: Err("no".to_owned()),
    };
    let reset = proto::Message::Actions(vec![action("reset", vec![])]);

    let mut session = Session::recording_from_start();
    let wire = |session: &mut Session<MemoryStore>, bytes: &[u8]| {
        session.inbox("wire", 0.0).frame(bytes);
    };
    wire(&mut session, &frame(&proto::Message::Hello(hello.clone())));
    session.inbox("app", 0.0).metadata(&metadata("°C"));
    wire(&mut session, &frame(&reset));
    session.inbox("app", 0.0).action_result(&result);
    let mut bytes = frame(&record(5, "", proto::level::INFO, "up"));
    bytes.extend(frame(&strings));
    wire(&mut session, &bytes);
    {
        let mut inbox = session.inbox("app", 0.0);
        inbox.sample(
            7,
            "records",
            [1u64, 2].map(|n| value::record(move |r| r.field("a", n))),
        );
        inbox.log(8, "app", proto::level::WARN, "hot");
    }
    wire(&mut session, &frame(&adc));
    wire(&mut session, &frame(&flags));
    wire(&mut session, &old_value);
    wire(&mut session, &old_metadata);
    let mut bytes = frame(&record(10, "", proto::level::INFO, "x"));
    bytes.extend(&malformed);
    bytes.extend(frame(&sample(11, "rpm", Uint(5))));
    wire(&mut session, &bytes);
    wire(&mut session, &unknown);
    wire(&mut session, &future);

    let mut expected: Vec<(&str, Vec<u8>)> = vec![
        ("wire", frame(&proto::Message::Hello(hello))),
        ("app", frame(&proto::Message::TraceMetadata(metadata("°C")))),
        ("wire", frame(&reset)),
        ("app", frame(&proto::Message::ActionResult(result))),
        ("wire", frame(&record(5, "", proto::level::INFO, "up"))),
        ("wire", frame(&strings)),
        ("app", frame(&sample(7, "records", records))),
        ("app", frame(&record(8, "app", proto::level::WARN, "hot"))),
        ("wire", frame(&adc)),
        ("wire", frame(&flags)),
        ("wire", old_value),
        ("wire", old_metadata),
        ("wire", frame(&record(10, "", proto::level::INFO, "x"))),
        ("wire", malformed.clone()),
        ("wire", frame(&sample(11, "rpm", Uint(5)))),
        ("wire", unknown),
        ("wire", future.clone()),
    ];
    let read = |file: &[u8]| {
        let mut items = vec![];
        let loaded = read_file(file, |source, item| {
            items.push((source.to_owned(), item.to_vec()));
        });
        assert_eq!(loaded.expect("loads").problem, None);
        items
    };
    let want = |expected: &[(&str, Vec<u8>)]| -> Vec<(String, Vec<u8>)> {
        expected
            .iter()
            .map(|(source, item)| ((*source).to_owned(), item.clone()))
            .collect()
    };
    let file = session.recorder.to_file();
    assert_eq!(read(&file), want(&expected));
    // the file starts with the header
    let mut plain = vec![];
    std::io::Read::read_to_end(
        &mut flate2::read::MultiGzDecoder::new(&file[..]),
        &mut plain,
    )
    .expect("gzip");
    let header = serde_cbor_2::to_vec(&Header {
        format: "blip recording".to_owned(),
        version: 3,
    })
    .expect("header");
    assert!(plain.starts_with(&header));
    assert_eq!(
        session.take_notices(),
        [(
            Level::Error,
            "Dropped a malformed block of samples from wire".to_owned()
        )]
    );
    assert!(session.store.traces.get("bad").is_none());
    expected.clear();

    // a recording that starts later begins with the latest descriptions
    session.recording = false;
    let rig2 = proto::Hello {
        name: Some("rig2".to_owned()),
        ..Default::default()
    };
    wire(&mut session, &frame(&proto::Message::Hello(rig2.clone())));
    session.inbox("app", 1.0).metadata(&metadata("K"));
    assert!(session.set_recording(true, true));
    assert_eq!(
        read(&session.recorder.to_file()),
        want(&[
            ("wire", frame(&proto::Message::Hello(rig2))),
            ("app", frame(&proto::Message::TraceMetadata(metadata("K")))),
            ("wire", frame(&reset)),
            (
                "wire",
                frame(&proto::Message::TraceMetadata(old_as_metadata))
            ),
        ])
    );
}

#[test]
fn a_malformed_block_is_dropped_alone() {
    // verifies REQ_PROTO_SAMPLES_APPLY
    let both = malformed_block();
    let mut sequence = frame(&record(10, "", 2, "hi"));
    sequence.extend(&both);
    sequence.extend(frame(&sample(20, "rpm", proto::Data::Uint(5))));
    let mut session = Session::recording_from_start();
    session.inbox("a", 0.0).frame(&sequence);
    assert_eq!(session.store.logs.entries().count(), 1);
    assert!(session.store.traces.get("rpm").is_some());
    assert!(session.store.traces.get("bad").is_none());
    assert_eq!(
        session.take_notices(),
        [(
            Level::Error,
            "Dropped a malformed block of samples from a".to_owned()
        )]
    );
    assert_eq!(session.take_notices(), []);
    session.inbox("", 0.0).frame(&both);
    assert_eq!(
        session.take_notices(),
        [(
            Level::Error,
            "Dropped a malformed block of samples".to_owned()
        )]
    );
}

#[test]
fn recorded_samples_are_unsaved_until_saved_cleared_or_replaced() {
    // verifies REQ_FILE_UNSAVED, REQ_LIB_UNSAVED
    let message = sample(1_000, "rpm", 1.0);
    let mut session = Session::default();
    // samples dropped while not recording are nothing to save
    session.inbox("sim", 0.0).message(&message);
    assert!(!session.is_unsaved());

    session.recording = true;
    session.inbox("sim", 0.0).message(&message);
    assert!(session.is_unsaved());
    session.mark_saved();
    assert!(!session.is_unsaved());
    // more recorded after the save is unsaved again
    session.inbox("sim", 0.0).message(&message);
    assert!(session.is_unsaved());
    // stopping keeps it unsaved
    session.set_recording(false, true);
    assert!(session.is_unsaved());

    session.clear_data();
    assert!(!session.is_unsaved());
    session.recording = true;
    session.inbox("sim", 0.0).message(&message);
    session.start_fresh(MemoryStore::default(), Recorder::default());
    assert!(!session.is_unsaved());
}

#[test]
fn the_first_source_to_open_keeps_an_unsaved_recording() {
    // verifies REQ_CONN_WS, REQ_FILE_UNSAVED, REQ_LIB_UNSAVED
    let message = sample(1_000, "rpm", 1.0);
    let mut session = Session::default();
    session.set_recording(true, true);
    session.inbox("old", 0.0).message(&message);
    session.set_recording(false, false);
    assert!(!session.first_opened());
    assert!(session.store.has_samples());

    // once saved, it starts afresh
    session.mark_saved();
    assert!(session.first_opened());
    assert!(!session.store.has_samples());
}

#[test]
fn a_session_waits_for_record_while_connected_without_samples() {
    // verifies REQ_LIB_UNSAVED
    let source = Scripted::default();
    let mut session = Session::default();
    assert!(!session.waiting_for_record());
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Message(sample(1_000, "rpm", 1.0)));
    session.update(0.0);
    assert!(session.waiting_for_record());

    session.set_recording(true, true);
    assert!(!session.waiting_for_record());
    source.tell(Told::Message(sample(2_000, "rpm", 2.0)));
    session.update(0.1);
    // stopped, the recorded samples are shown
    session.set_recording(false, true);
    assert!(!session.waiting_for_record());
}

#[test]
fn a_kept_recording_takes_no_logs_of_a_new_connection() {
    // verifies REQ_CONN_WS, REQ_FILE_UNSAVED, REQ_LIB_UNSAVED
    let mut session = Session::default();
    session.set_recording(true, true);
    session
        .inbox("old", 0.0)
        .message(&sample(1_000, "rpm", 1.0));
    session.set_recording(false, false);
    assert!(!session.first_opened());
    let log = record(9_000_000_000, "log/sim", proto::level::WARN, "hot");
    session.inbox("new", 0.0).message(&log);
    assert!(session.store.logs.get("log/sim").is_none());
    assert_eq!(session.store.time_span(), Some((1_000, 1_000)));
}

/// Opens `source` with a Hello of `clock`.
fn open_with(source: &Scripted, clock: proto::Clock) {
    source.tell(Told::Opened);
    source.tell(Told::Message(proto::Message::Hello(hello(
        1,
        None,
        Some(clock),
    ))));
}

#[test]
fn the_clock_of_a_source_that_ended_drops_nothing_of_a_new_recording() {
    // verifies REQ_CONN_TIMELINE, REQ_FILE_REENCODE
    use proto::Clock::{Boot, Epoch};
    const UTC: u64 = 1_700_000_000_000_000_000;
    // the epoch source is removed, closes or breaks, also while it is recorded alone and
    // the source since boot connects after it
    for (end, one_after_other) in [
        (None, false),
        (Some(Told::Closed), false),
        (Some(Told::Failed("unplugged".to_owned())), false),
        (Some(Told::Closed), true),
    ] {
        let (a, b) = (Scripted::default(), Scripted::default());
        let mut session = Session::default();
        let id = session.add_source("a", a.clone());
        open_with(&a, Epoch);
        if one_after_other {
            session.update(0.0);
            session.set_recording(true, true);
            a.tell(Told::Message(sample(UTC, "x", 1.0)));
            session.update(0.1);
            session.set_recording(false, true);
        } else {
            session.add_source("b", b.clone());
            open_with(&b, Boot);
            session.update(0.0);
        }
        match end {
            Some(end) => a.tell(end),
            None => session.remove_source(id),
        }
        session.update(0.2);
        if one_after_other {
            session.add_source("b", b.clone());
            open_with(&b, Boot);
            session.update(0.3);
            // the recording that is not saved yet stays
            assert_eq!(session.store.time_span(), Some((UTC, UTC)));
        }
        assert!(session.set_recording(true, true));
        b.tell(Told::Message(sample(5_000, "x", 2.0)));
        session.update(0.4);
        assert_eq!(session.store.time_span(), Some((5_000, 5_000)));

        let mut loaded = MemoryStore::default();
        let mut reader = FileReader::new(session.recorder.to_file()).unwrap();
        assert!(reader.read(|| true, &mut loaded));
        assert_eq!(loaded.time_span(), Some((5_000, 5_000)));
    }
}

#[test]
fn a_clock_holds_while_a_source_of_its_name_is_open() {
    // verifies REQ_CONN_TIMELINE, REQ_LIB_SOURCE_SAME_NAME
    use proto::Clock::{Boot, Epoch};
    let time_base = |session: &Session| session.store.time_base();
    let (a, again, b) = (
        Scripted::default(),
        Scripted::default(),
        Scripted::default(),
    );
    let mut session = Session::recording_from_start();
    session.add_source("t", a.clone());
    session.add_source("t", again.clone());
    open_with(&a, Epoch);
    open_with(&again, Epoch);
    session.update(0.0);
    a.tell(Told::Closed);
    session.update(0.1);
    session.clear_data();
    assert_eq!(time_base(&session), Some(TimeBase::Unix));

    // the last one ends and connects again during the recording, with a time that would
    // be guessed as one since boot
    again.tell(Told::Message(sample(5_000, "x", 1.0)));
    again.tell(Told::Closed);
    session.update(0.2);
    let back = Scripted::default();
    session.add_source("t", back.clone());
    open_with(&back, Epoch);
    back.tell(Told::Message(sample(6_000, "x", 2.0)));
    session.update(0.3);
    assert_eq!(session.store.traces.times_of("x").len(), 2);
    back.tell(Told::Closed);
    session.update(0.4);
    session.take_notices();

    // what a source since boot sends into that recording is dropped, and the user told
    session.add_source("b", b.clone());
    open_with(&b, Boot);
    b.tell(Told::Message(sample(7_000, "x", 3.0)));
    session.update(0.5);
    assert_eq!(session.store.traces.times_of("x").len(), 2);
    let notices = session.take_notices();
    assert!(
        notices.iter().any(|(_, text)| text.contains("clocks")),
        "{notices:?}"
    );
}

#[test]
fn the_recording_holds_what_the_store_dropped() {
    // verifies REQ_MEM_RECORDING
    let mut session = Session::recording_from_start();
    session.store.set_memory_limit(1 << 18);
    for i in 0..50_000u64 {
        let frame = frame(&sample(i * 1_000_000, "a", i as f64));
        session.inbox("t", 0.0).frame(&frame);
    }
    assert!(session.store.dropped_before().is_some());
    assert!(session.store.memory_used() <= 1 << 18);
    assert!(session.is_unsaved());
    let mut store = MemoryStore::default();
    store.set_memory_limit(u64::MAX);
    let mut reader = crate::store::recording::FileReader::new(session.recorder.to_file()).unwrap();
    assert!(reader.read(|| true, &mut store));
    assert_eq!(store.traces.times_of("a").len(), 50_000);
}
