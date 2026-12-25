use super::*;
use crate::store::session::Session;
use crate::store::testing::{FakeTarget, Scripted, Told, action, frame, sample};
use crate::store::{MemoryStore, Times};
use serde_json::json;

const S: u64 = 1_000_000_000;
const MS: u64 = 1_000_000;

fn send(server: &Server, tool: &str, args: Value) -> oneshot::Receiver<CallToolResult> {
    let (reply, receiver) = oneshot::channel();
    let call = Call {
        tool: tool.to_owned(),
        args: args.as_object().cloned().unwrap(),
        reply,
    };
    server.handler.calls.send(Message::Call(call)).unwrap();
    receiver
}

fn answer(mut receiver: oneshot::Receiver<CallToolResult>) -> Result<Value, String> {
    unpack(receiver.try_recv().expect("the call is answered"))
}

fn unpack(result: CallToolResult) -> Result<Value, String> {
    if result.is_error == Some(true) {
        Err(result.content[0].as_text().unwrap().text.clone())
    } else {
        Ok(result.structured_content.unwrap())
    }
}

fn ask(
    server: &mut Server,
    session: &mut Session,
    now: f64,
    tool: &str,
    args: Value,
) -> Result<Value, String> {
    let receiver = send(server, tool, args);
    server.poll(session, now);
    answer(receiver)
}

/// Asks `tool` and expects an answer.
fn read(server: &mut Server, session: &mut Session, tool: &str, args: Value) -> Value {
    ask(server, session, 0.0, tool, args).unwrap()
}

fn error(server: &mut Server, session: &mut Session, tool: &str, args: Value) -> String {
    ask(server, session, 0.0, tool, args).unwrap_err()
}

fn server() -> Server {
    Server::new("test", "0")
}

/// The notes of an answer.
fn notes(answer: &Value) -> Vec<&str> {
    answer["notes"]
        .as_array()
        .map(|notes| notes.iter().map(|note| note.as_str().unwrap()).collect())
        .unwrap_or_default()
}

#[test]
fn the_server_answers_through_the_session_of_a_loop() {
    // verifies REQ_LIB_MCP
    let mut server = server();
    let mut session = Session::default();
    let source = Scripted::default();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    source.tell(Told::Message(sample(1, "x", proto::Data::Float(1.0))));
    for turn in 0..3 {
        session.update(f64::from(turn));
        let status = ask(
            &mut server,
            &mut session,
            f64::from(turn),
            "status",
            json!({}),
        );
        assert_eq!(
            status.unwrap()["connections"],
            json!([{"name": "sim", "url": "sim", "open": true}])
        );
    }
    let tools = server.handler.tools.clone();
    for tool in tools.iter() {
        assert!(!tool.description.as_deref().unwrap_or_default().is_empty());
        assert_eq!(tool.input_schema["type"], "object", "{}", tool.name);
        let answer = ask(&mut server, &mut session, 0.0, &tool.name, json!({}));
        assert!(
            !answer
                .unwrap_or_default()
                .to_string()
                .contains("Unknown tool")
        );
    }
}

#[test]
fn answers_stay_small_whatever_the_data() {
    // verifies REQ_LIB_MCP_LIST, REQ_LIB_MCP_READ_LOGS, REQ_LIB_MCP_READ_TRACE, REQ_LIB_MCP_SMALL
    let mut lengths = vec![];
    for scale in [1_u64, 10] {
        let mut server = server();
        let mut session = Session::recording_from_start();
        let mut inbox = session.inbox("sim", 0.0);
        let times = Times::Period {
            timestamp: 0,
            period: MS,
        };
        inbox.samples(
            "big",
            times,
            (0..scale * 1_000_000).map(|i| (i % 1000) as f64),
        );
        for i in 0..scale * 20_000 {
            inbox.log((i + 1) * MS, &format!("log/{}", i % 100), 2, "m");
        }
        for i in 0..20_000 {
            inbox.sample(0, &format!("p/{i:05}"), 1.0);
        }
        let mut calls = vec![];
        for (tool, args) in [
            ("list", json!({})),
            ("list", json!({"limit": 10000})),
            ("read_trace", json!({"path": "big"})),
            ("read_trace", json!({"path": "big", "max_points": 10000})),
            ("read_logs", json!({})),
            ("read_logs", json!({"limit": 10000})),
        ] {
            calls.push(read(&mut server, &mut session, tool, args));
        }
        let [list, list_all, trace, trace_more, logs, logs_all] = &calls[..] else {
            unreachable!()
        };
        assert_eq!(list["traces"].as_array().unwrap().len(), 100);
        assert_eq!(list["next_cursor"], "100");
        let entries = |answer: &Value| {
            ["traces", "logs", "actions"]
                .iter()
                .map(|key| answer[key].as_array().unwrap().len())
                .sum::<usize>()
        };
        assert_eq!(entries(list_all), 500);
        assert_eq!(notes(list_all), ["limit 10000 cut to 500"]);
        assert!(trace["points"].as_array().unwrap().len() <= 100);
        assert_eq!(trace["thinned"], true);
        assert!(trace_more["points"].as_array().unwrap().len() <= 1000);
        assert_eq!(notes(trace_more), ["max_points 10000 cut to 1000"]);
        assert_eq!(logs["records"].as_array().unwrap().len(), 50);
        assert!(logs["next_cursor"].is_string());
        assert_eq!(logs_all["records"].as_array().unwrap().len(), 500);
        assert_eq!(notes(logs_all), ["limit 10000 cut to 500"]);
        lengths.push(
            calls
                .iter()
                .map(|call| call.to_string().len())
                .collect::<Vec<_>>(),
        );
    }
    for (small, large) in lengths[0].iter().zip(&lengths[1]) {
        assert!(*large as f64 <= *small as f64 * 1.5, "{small} then {large}");
    }
}

#[test]
fn times_are_seconds_since_the_origin_and_errors_say_what_is_wrong() {
    // verifies REQ_LIB_MCP_ERRORS, REQ_LIB_MCP_TIME
    let origin = 1_700_000_000_123_456_789;
    let mut server = server();
    let mut session = Session::recording_from_start();
    session.inbox("sim", 0.0).sample(origin, "x", 1.0);
    session
        .inbox("sim", 0.0)
        .sample(origin + 1_500 * MS, "x", 2.0);
    let status = read(&mut server, &mut session, "status", json!({}));
    assert_eq!(status["origin_ns"], "1700000000123456789");
    let trace = read(
        &mut server,
        &mut session,
        "read_trace",
        json!({"path": "x"}),
    );
    assert_eq!(trace["points"], json!([[0.0, 1.0], [1.5, 2.0]]));

    let unknown = error(&mut server, &mut session, "nope", json!({}));
    assert!(
        unknown.contains("nope") && unknown.contains("status"),
        "{unknown}"
    );
    let mut args = |args| error(&mut server, &mut session, "read_trace", args);
    assert!(args(json!({"path": 5})).contains("invalid type"));
    assert!(args(json!({})).contains("missing field `path`"));
    assert!(args(json!({"path": "x", "when": 1})).contains("unknown field"));
    assert!(ask(&mut server, &mut session, 0.0, "status", json!({})).is_ok());
}

#[test]
fn status_tells_the_session() {
    // verifies REQ_LIB_MCP_STATUS
    let mut server = server();
    let mut session = Session::default();
    assert_eq!(
        read(&mut server, &mut session, "status", json!({})),
        json!({"recording": false, "unsaved": false, "connections": [], "span": null,
            "origin_ns": null, "time_base": null})
    );
    let mut session = Session::recording_from_start();
    session.inbox("sim", 0.0).sample(0, "x", 1.0);
    session.inbox("sim", 0.0).sample(2 * S, "x", 2.0);
    let status = read(&mut server, &mut session, "status", json!({}));
    assert_eq!(status["recording"], true);
    assert_eq!(status["unsaved"], true);
    assert_eq!(status["span"], json!([0.0, 2.0]));
    assert_eq!(status["time_base"], "boot");
}

#[test]
fn list_gives_kinds_prefixes_and_pages() {
    // verifies REQ_LIB_MCP_LIST
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.sample(0, "a.x", 1.0);
    inbox.sample(0, "a.y", 5_i64);
    inbox.sample(0, "b", "on");
    inbox.metadata(&proto::TraceMetadata {
        path: "a.y".to_owned(),
        unit: "m".to_owned(),
        description: String::new(),
        labels: [(0, "off".to_owned())].into(),
        range: Some(proto::ExpectedRange {
            min: 0.0,
            max: 10.0,
        }),
    });
    inbox.log(0, "motor", 2, "one");
    inbox.log(1, "motor", 2, "two");
    let speed = proto::ActionDescriptor {
        params: vec![proto::Param {
            name: "speed".to_owned(),
            kind: proto::ParamKind::Float {
                min: None,
                max: None,
                step: None,
            },
            unit: String::new(),
            default: None,
        }],
        readback: Some("a.x".to_owned()),
        ..action("motor/speed", vec![])
    };
    inbox.actions(&[
        speed,
        proto::ActionDescriptor {
            confirm: true,
            ..action("reboot", vec![])
        },
    ]);

    let all = read(&mut server, &mut session, "list", json!({}));
    let traces = all["traces"].as_array().unwrap();
    let paths: Vec<_> = traces
        .iter()
        .map(|trace| trace["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["a.x", "a.y", "b"]);
    assert_eq!(traces[1]["unit"], "m");
    assert_eq!(traces[1]["labels"], json!({"0": "off"}));
    assert_eq!(traces[1]["expected"], json!([0.0, 10.0]));
    assert_eq!(all["logs"], json!([{"path": "motor", "records": 2}]));
    let actions = all["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0]["source"], "sim");
    assert_eq!(actions[0]["path"], "motor/speed");
    assert_eq!(actions[0]["readback"], "a.x");

    let prefixed = json!({"kind": "traces", "prefix": "a."});
    let some = read(&mut server, &mut session, "list", prefixed);
    assert_eq!(some["traces"].as_array().unwrap().len(), 2);
    assert!(some.get("logs").is_none());

    let mut session = Session::recording_from_start();
    for i in 0..250 {
        session
            .inbox("sim", 0.0)
            .sample(0, &format!("p{i:03}"), 1.0);
    }
    let (mut seen, mut cursor) = (vec![], None);
    for expected in [100, 100, 50] {
        let args = json!({"kind": "traces", "limit": 100, "cursor": cursor});
        let page = read(&mut server, &mut session, "list", args);
        let traces = page["traces"].as_array().unwrap();
        assert_eq!(traces.len(), expected);
        seen.extend(
            traces
                .iter()
                .map(|trace| trace["path"].as_str().unwrap().to_owned()),
        );
        cursor = page
            .get("next_cursor")
            .map(|cursor| cursor.as_str().unwrap().to_owned());
    }
    assert_eq!(cursor, None);
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 250);
}

#[test]
fn the_tools_list_and_read_a_declared_trace() {
    // verifies REQ_LIB_MCP_LIST, REQ_LIB_MCP_READ_TRACE
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.sample(0, "a", 1.0);
    inbox.sample(0, "c", 1.0);
    inbox.metadata(&proto::TraceMetadata {
        path: "b".to_owned(),
        unit: "V".to_owned(),
        ..Default::default()
    });
    let declared = json!({"path": "b", "samples": 0, "unit": "V"});
    let first = read(
        &mut server,
        &mut session,
        "list",
        json!({"kind": "traces", "limit": 2}),
    );
    assert_eq!(first["traces"][1], declared);
    let args = json!({"kind": "traces", "limit": 2, "cursor": first["next_cursor"]});
    let next = read(&mut server, &mut session, "list", args);
    assert_eq!(next["traces"][0]["path"], "c");
    let prefixed = read(&mut server, &mut session, "list", json!({"prefix": "b"}));
    assert_eq!(prefixed["traces"], json!([declared]));
    let empty = json!({"path": "b", "samples": 0, "changes": [], "more": false});
    assert_eq!(
        read(
            &mut server,
            &mut session,
            "read_trace",
            json!({"path": "b"})
        ),
        empty
    );
    let at = error(
        &mut server,
        &mut session,
        "read_trace",
        json!({"path": "b", "at": 0.0}),
    );
    assert_eq!(at, "b has no samples yet.");

    session.inbox("sim", 0.0).sample(1, "b", 2.0);
    let listed = read(&mut server, &mut session, "list", json!({"prefix": "b"}));
    assert_eq!(listed["traces"][0]["kind"], "float");
    let read_b = read(
        &mut server,
        &mut session,
        "read_trace",
        json!({"path": "b"}),
    );
    assert_eq!(read_b["samples"], 1);
}

#[test]
fn read_trace_thins_reads_changes_and_values() {
    // verifies REQ_LIB_MCP_READ_TRACE, REQ_LIB_MCP_SMALL
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    let period = Times::Period {
        timestamp: 0,
        period: MS,
    };
    let x = (0..10_000).map(|i| match i {
        5000 => Some(100.0),
        7000 => None,
        _ => Some(0.0),
    });
    inbox.samples("x", period, x);
    inbox.samples("y", period, [Some(1.0), None, Some(3.0)]);
    let seconds = [0, S, 2 * S, 3 * S, 4 * S, 5 * S];
    inbox.samples("b", Times::Each(&seconds[..4]), [false, false, true, true]);
    inbox.samples("s", Times::Each(&seconds), ["a", "b", "a", "b", "a", "b"]);
    inbox.samples("mode", Times::Each(&seconds[..3]), [0_i64, 0, 1]);
    inbox.metadata(&proto::TraceMetadata {
        path: "mode".to_owned(),
        unit: String::new(),
        description: String::new(),
        labels: [(0, "idle".to_owned()), (1, "run".to_owned())].into(),
        range: None,
    });
    inbox.samples("arr", Times::Each(&seconds[..2]), [[1_i64, 2], [3, 4]]);
    let mut trace = |args| read(&mut server, &mut session, "read_trace", args);

    let thinned = trace(json!({"path": "x"}));
    assert_eq!(thinned["samples"], 10_000);
    assert_eq!(thinned["thinned"], true);
    let points = thinned["points"].as_array().unwrap();
    assert!(points.len() <= 100);
    assert_eq!(
        points
            .iter()
            .filter(|point| point[1] == json!(100.0))
            .count(),
        1
    );
    assert_eq!(points.iter().filter(|point| point[1].is_null()).count(), 1);
    assert_eq!(
        trace(json!({"path": "x", "from": 4, "to": 6}))["samples"],
        2001
    );
    let more = trace(json!({"path": "x", "max_points": 5000}));
    assert!(more["points"].as_array().unwrap().len() <= 1000);
    assert_eq!(notes(&more), ["max_points 5000 cut to 1000"]);

    let y = trace(json!({"path": "y"}));
    assert_eq!(
        y["points"],
        json!([[0.0, 1.0], [0.001, null], [0.002, 3.0]])
    );
    assert_eq!(y["thinned"], false);
    let b = trace(json!({"path": "b"}));
    assert_eq!(b["changes"], json!([[0.0, false], [2.0, true]]));
    assert_eq!(b["more"], false);
    let s = trace(json!({"path": "s", "max_points": 2}));
    assert_eq!(s["changes"].as_array().unwrap().len(), 4);
    assert_eq!(s["more"], true);
    assert_eq!(s["next_from"], 4.0);
    assert_eq!(notes(&s), ["max_points 2 raised to 4"]);
    assert_eq!(
        trace(json!({"path": "mode"}))["changes"],
        json!([[0.0, "idle"], [2.0, "run"]])
    );
    let at = trace(json!({"path": "x", "at": 5.0005}));
    assert_eq!(
        (at["t"].clone(), at["value"].clone()),
        (json!(5.0), json!(100.0))
    );
    assert_eq!(
        trace(json!({"path": "arr[1]"}))["points"],
        json!([[0.0, 2.0], [1.0, 4.0]])
    );

    let mut refuse = |args| error(&mut server, &mut session, "read_trace", args);
    assert!(refuse(json!({"path": "arr"})).contains("array"));
    assert!(refuse(json!({"path": "x", "at": 1, "from": 0})).contains("`at`"));
    assert!(refuse(json!({"path": "nope"})).contains("list"));
}

/// Asserts that `actual` is `expected`, numbers within 1e-9.
fn assert_close(actual: &Value, expected: &Value) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() < 1e-9, "{a} is not {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{actual} is not {expected}");
            a.iter().zip(e).for_each(|(a, e)| assert_close(a, e));
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{actual} is not {expected}");
            for (key, e) in e {
                let a = a.get(key);
                assert_close(a.unwrap_or_else(|| panic!("no {key} in {actual}")), e);
            }
        }
        _ => assert_eq!(actual, expected),
    }
}

#[test]
fn read_trace_answers_with_buckets() {
    // verifies REQ_LIB_MCP_READ_AGGS, REQ_LIB_MCP_READ_BUCKETS, REQ_LIB_MCP_READ_LIMITS
    // verifies REQ_LIB_QUERY_FILL
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    let seconds = [0.0, 0.25, 1.0, 1.5, 3.0, 3.5];
    let values = [1.0, 3.0, 2.0, 6.0, 4.0, 4.0];
    let times = seconds.map(|s| (s * 1e9) as u64);
    inbox.samples("v", Times::Each(&times), values);
    let period = Times::Period {
        timestamp: 0,
        period: MS,
    };
    inbox.samples("x", period, (0..10_000).map(|_| 0.0));
    inbox.samples("h", Times::Each(&[0, 9, 20]), [0.0, 10.0, 0.0]);
    inbox.sample(0, "s", "on");
    inbox.sample(S / 2, "s", None::<&str>);
    inbox.sample(3 * S, "s", "off");
    let mut trace = |args| ask(&mut server, &mut session, 0.0, "read_trace", args);

    let v = |mut args: Value| {
        args["path"] = json!("v");
        args["from"] = json!(0);
        args["to"] = json!(3.5);
        args
    };
    // the cut and the empty buckets as the answer gives them, each bucket as its time and
    // count; what a bucket holds is that of `query::reduce` (its tests)
    let thirds = json!([[0.0, 2], [1.0, 2], [3.0, 2]]);
    let rows = [
        (json!({"every_s": 1}), json!(1.0), thirds.clone()),
        (json!({"every_s": 1, "fill": "none"}), json!(1.0), thirds),
        (
            json!({"every_s": 1, "fill": "null"}),
            json!(1.0),
            json!([[0.0, 2], [1.0, 2], [2.0, null], [3.0, 2]]),
        ),
        (
            json!({"every_s": 1, "fill": "previous"}),
            json!(1.0),
            json!([[0.0, 2], [1.0, 2], [2.0, 0], [3.0, 2]]),
        ),
        (
            json!({"buckets": 2}),
            json!(1.750_000_000_5),
            json!([[0.0, 4], [1.75, 2]]),
        ),
        // neither cut: the whole range
        (json!({"fill": "null"}), Value::Null, json!([[0.0, 6]])),
    ];
    for (args, every_s, buckets) in rows {
        let answer = trace(v(args.clone())).unwrap();
        let cuts: Vec<Value> = (answer["buckets"].as_array().unwrap().iter())
            .map(|bucket| json!([bucket["t"], bucket["count"]]))
            .collect();
        let got = json!([answer["samples"], answer["every_s"], cuts]);
        assert_close(&got, &json!([6, every_s, buckets]));
    }
    // the default aggregates
    assert_eq!(
        trace(v(json!({"fill": "null"}))),
        trace(v(json!({"aggregates": ["count", "min", "max", "mean"]})))
    );

    // the answer and every aggregate of the whole range: by count, and by the time a
    // value holds
    let names = [
        "count",
        "first",
        "last",
        "min",
        "max",
        "mean",
        "rms",
        "stddev",
        "mean_time",
        "rms_time",
        "stddev_time",
    ];
    let all = trace(v(json!({"aggregates": names, "quantiles": [0.5, 0.99]}))).unwrap();
    let (mean, square) = (20.0_f64 / 6.0, 82.0_f64 / 6.0);
    // 1 for 0.25 s, 3 for 0.75 s, 2 for 0.5 s, 6 for 1.5 s, 4 for 0.5 s, the newest 0
    let (mean_time, square_time) = (14.5_f64 / 3.5, 71.0_f64 / 3.5);
    let expected = json!({"t": 0.0, "count": 6, "first": [0.0, 1.0], "last": [3.5, 4.0],
        "min": [0.0, 1.0], "max": [1.5, 6.0], "mean": mean, "rms": square.sqrt(),
        "stddev": (square - mean * mean).sqrt(), "mean_time": mean_time,
        "rms_time": square_time.sqrt(),
        "stddev_time": (square_time - mean_time * mean_time).sqrt(),
        // numpy's: 3 + 0.5 · (4 − 3) and 4 + 0.95 · (6 − 4)
        "p50": 3.5, "p99": 5.9});
    assert_close(
        &all,
        &json!({"path": "v", "samples": 6, "buckets": [expected]}),
    );
    // an empty bucket filled with the sample before it, 6 at 1.5 s
    let filled = json!({"every_s": 1, "fill": "previous", "aggregates": names, "quantiles": [0.5]});
    let six = json!([1.5, 6.0]);
    assert_close(
        &trace(v(filled)).unwrap()["buckets"][2],
        &json!({"t": 2.0, "count": 0, "first": six, "last": six, "min": six, "max": six,
            "mean": 6.0, "rms": 6.0, "stddev": 0.0, "mean_time": 6.0, "rms_time": 6.0,
            "stddev_time": 0.0, "p50": 6.0}),
    );
    let rows = [
        // the last sample of a bucket holds until the next bucket: 0 for 9 ns, 10 for 1 ns
        (
            json!({"path": "h", "from": 0, "to": 1e-7, "every_s": 1e-8, "aggregates": ["mean_time"]}),
            json!([{"t": 0.0, "mean_time": 1.0}, {"t": 2e-8, "mean_time": 0.0}]),
        ),
        // a text fills with no sample, also where the one before is a null
        (
            json!({"path": "s", "from": 1, "to": 2, "every_s": 1, "fill": "previous",
                "aggregates": ["count", "first"]}),
            json!([{"t": 1.0, "count": 0, "first": null}, {"t": 2.0, "count": 0, "first": null}]),
        ),
    ];
    for (args, buckets) in rows {
        assert_close(&trace(args).unwrap()["buckets"], &buckets);
    }

    // the smallest step of at most 1000 buckets, from the origin and later in the data
    let x = |mut args: Value| {
        args["path"] = json!("x");
        args
    };
    let late = |every_s: f64| x(json!({"from": 5, "to": 6, "every_s": every_s}));
    let cuts = [
        (
            x(json!({"every_s": 0.001})),
            "gives 10000 buckets",
            0.009_999_001,
        ),
        (x(json!({"buckets": 5000})), "more than 1000", 0.009_999_001),
        (late(0.0001), "gives 10001 buckets", 0.001_000_167),
    ];
    for (args, refusal, smallest) in cuts {
        let error = trace(args.clone()).unwrap_err();
        assert!(error.contains(refusal), "{error}");
        assert!(
            error.contains(&format!("`every_s` {smallest} or more")),
            "{error}"
        );
        let mut fits = args.clone();
        fits["every_s"] = json!(smallest);
        fits.as_object_mut().unwrap().remove("buckets");
        let answer = trace(fits.clone()).unwrap();
        assert_eq!(answer["buckets"].as_array().unwrap().len(), 1000, "{fits}");
        fits["every_s"] = json!(smallest - 1e-9);
        assert!(trace(fits).unwrap_err().contains("1001 buckets"));
    }
    for (args, refusal) in [
        (json!({"every_s": 1, "buckets": 2}), "not both"),
        (json!({"at": 1, "every_s": 1}), "`at`"),
        (json!({"at": 1, "fill": "null"}), "`at`"),
        (json!({"buckets": 0}), "1 or more"),
        (json!({"every_s": 1e-10}), "less than a nanosecond"),
        (json!({"quantiles": [1.5]}), "not from 0 to 1"),
    ] {
        let error = trace(x(args)).unwrap_err();
        assert!(error.contains(refusal), "{error}");
    }
}

#[test]
fn read_logs_filters_and_pages() {
    // verifies REQ_LIB_MCP_READ_LOGS
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.log(S, "motor", 2, "start");
    inbox.log(2 * S, "motor", 3, "hot");
    inbox.log(3 * S, "power", 4, "low");
    inbox.log(4 * S, "motor", 2, "hot again");
    let mut logs = |args| read(&mut server, &mut session, "read_logs", args);
    let messages = |answer: &Value| -> Vec<String> {
        let records = answer["records"].as_array().unwrap();
        records
            .iter()
            .map(|record| record["message"].as_str().unwrap().to_owned())
            .collect()
    };

    let all = logs(json!({}));
    assert_eq!(messages(&all), ["start", "hot", "low", "hot again"]);
    assert_eq!(
        all["records"][0],
        json!({"t": 0.0, "path": "motor", "level": "info", "message": "start"})
    );
    assert_eq!(all["records"][2]["level"], "error");
    assert_eq!(
        messages(&logs(json!({"paths": ["motor"]}))),
        ["start", "hot", "hot again"]
    );
    assert_eq!(
        messages(&logs(json!({"min_level": "warn"}))),
        ["hot", "low"]
    );
    assert_eq!(
        messages(&logs(json!({"pattern": "hot"}))),
        ["hot", "hot again"]
    );
    assert_eq!(messages(&logs(json!({"from": 1, "to": 2}))), ["hot", "low"]);
    let page = logs(json!({"limit": 2}));
    assert_eq!(messages(&page), ["start", "hot"]);
    assert_eq!(page["next_cursor"], "2");
    let rest = logs(json!({"limit": 2, "cursor": "2"}));
    assert_eq!(messages(&rest), ["low", "hot again"]);
    assert!(rest.get("next_cursor").is_none());
    assert_eq!(
        notes(&logs(json!({"limit": 900}))),
        ["limit 900 cut to 500"]
    );
    let refused = error(
        &mut server,
        &mut session,
        "read_logs",
        json!({"pattern": "("}),
    );
    assert!(refused.contains("pattern"), "{refused}");
}

#[test]
fn read_logs_pages_through_records_of_one_time() {
    // verifies REQ_LIB_MCP_READ_LOGS
    let mut server = server();
    let mut session = Session::recording_from_start();
    let mut inbox = session.inbox("sim", 0.0);
    inbox.log(S, "a", 2, "first");
    inbox.log(S, "b", 2, "second");
    let mut logs = |args| read(&mut server, &mut session, "read_logs", args);
    let page = logs(json!({"limit": 1}));
    assert_eq!(page["records"][0]["message"], "first");
    let page = logs(json!({"limit": 1, "cursor": page["next_cursor"]}));
    assert_eq!(page["records"][0]["message"], "second");
    assert!(page.get("next_cursor").is_none());
}

#[test]
fn reads_say_that_nothing_is_recorded() {
    // verifies REQ_LIB_MCP_NEEDS_RECORDING
    let mut server = server();
    let mut session: Session<MemoryStore> = Session::default();
    let source = Scripted::default();
    session.add_source("sim", source.clone());
    source.tell(Told::Opened);
    session.update(0.0);
    assert!(
        error(
            &mut server,
            &mut session,
            "read_trace",
            json!({"path": "x"})
        )
        .contains("`record`")
    );
    assert!(error(&mut server, &mut session, "read_logs", json!({})).contains("`record`"));
    let list = read(&mut server, &mut session, "list", json!({}));
    assert!(notes(&list)[0].contains("`record`"));
    assert!(!session.recording);
}

/// Asks `tool` without waiting for the answer.
fn start(
    server: &mut Server,
    session: &mut Session,
    now: f64,
    tool: &str,
    args: Value,
) -> oneshot::Receiver<CallToolResult> {
    let receiver = send(server, tool, args);
    server.poll(session, now);
    receiver
}

fn pending(receiver: &mut oneshot::Receiver<CallToolResult>) -> bool {
    receiver.try_recv().is_err()
}

/// A session recording, with the source "sim" open.
fn connected(name: &str, recording: bool) -> (Session, Scripted) {
    let mut session: Session = Session::default();
    session.recording = recording;
    let source = Scripted::default();
    session.add_source(name, source.clone());
    source.tell(Told::Opened);
    session.update(0.0);
    (session, source)
}

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("blip-mcp-{}-{name}", std::process::id()))
}

#[test]
fn connect_answers_once_open_or_with_the_failure() {
    // verifies REQ_LIB_MCP_CONNECT, REQ_LIB_MCP_ERRORS, REQ_LIB_MCP_STATUS
    let sample = sample(1, "x", proto::Data::Float(1.0));
    let address = FakeTarget::serve(
        "127.0.0.1:0/ws",
        FakeTarget::frames(&[frame(&sample)], false),
    )
    .url;
    let mut server = server();
    let mut session: Session = Session::default();
    let start_time = std::time::Instant::now();
    let mut connect = |address: &str| {
        let mut receiver = send(&server, "connect", json!({"url": address}));
        loop {
            let now = start_time.elapsed().as_secs_f64();
            session.update(now);
            server.poll(&mut session, now);
            assert!(now < 6.0, "no answer");
            if let Ok(result) = receiver.try_recv() {
                return unpack(result);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(connect(&address).unwrap(), json!({"name": "ws"}));
    let status = read(&mut server, &mut session, "status", json!({}));
    assert_eq!(
        status["connections"],
        json!([{"name": "ws", "url": address, "open": true}])
    );
    let again = error(
        &mut server,
        &mut session,
        "connect",
        json!({"url": address}),
    );
    assert!(again.contains("exists"), "{again}");
    read(
        &mut server,
        &mut session,
        "disconnect",
        json!({"name": "ws"}),
    );
    let status = read(&mut server, &mut session, "status", json!({}));
    assert_eq!(status["connections"], json!([]));
    let none = error(
        &mut server,
        &mut session,
        "disconnect",
        json!({"name": "none"}),
    );
    assert!(none.contains("`status`"), "{none}");
}

#[test]
fn connect_to_a_closed_port_fails() {
    // verifies REQ_LIB_MCP_CONNECT
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}/ws", listener.local_addr().unwrap());
    drop(listener);
    let mut server = server();
    let mut session: Session = Session::default();
    let mut receiver = send(&server, "connect", json!({"url": address}));
    let start_time = std::time::Instant::now();
    let failed = loop {
        let now = start_time.elapsed().as_secs_f64();
        assert!(now < 6.0, "no answer");
        session.update(now);
        server.poll(&mut session, now);
        if let Ok(result) = receiver.try_recv() {
            break unpack(result).unwrap_err();
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(failed.contains("Cannot connect"), "{failed}");
}

#[test]
fn a_connect_that_is_disconnected_before_it_opens_says_so() {
    // verifies REQ_LIB_MCP_CONNECT
    // takes the connection but never answers it
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}/ws", listener.local_addr().unwrap());
    let mut server = server();
    let mut session: Session = Session::default();
    let args = json!({"url": address});
    let mut connect = start(&mut server, &mut session, 0.0, "connect", args);
    assert!(pending(&mut connect));
    let args = json!({"name": "ws"});
    let disconnect = start(&mut server, &mut session, 0.1, "disconnect", args);
    assert_eq!(answer(disconnect).unwrap(), json!({}));
    let closed = answer(connect).unwrap_err();
    assert!(closed.contains("closed before it opened"), "{closed}");
}

fn param(name: &str) -> proto::Param {
    proto::Param {
        name: name.to_owned(),
        kind: proto::ParamKind::Float {
            min: None,
            max: None,
            step: None,
        },
        unit: String::new(),
        default: None,
    }
}

#[test]
fn invoke_sends_and_tells_the_outcome() {
    // verifies REQ_LIB_MCP_INVOKE
    let mut server = server();
    let (mut session, sim) = connected("sim", true);
    let sim2 = Scripted::default();
    session.add_source("sim2", sim2.clone());
    sim2.tell(Told::Opened);
    session.update(0.0);
    let action = |path: &str| proto::ActionDescriptor {
        description: path.to_owned(),
        ..action(path, vec![])
    };
    session.inbox("sim", 0.0).actions(&[
        proto::ActionDescriptor {
            params: vec![param("speed")],
            ..action("set_speed")
        },
        proto::ActionDescriptor {
            confirm: true,
            ..action("reboot")
        },
        proto::ActionDescriptor {
            enabled: false,
            disabled_reason: Some("moving".to_owned()),
            ..action("calibrate")
        },
        action("dup"),
    ]);
    session.inbox("sim2", 0.0).actions(&[action("dup")]);
    let sent = || sim.sent.borrow().len() + sim2.sent.borrow().len();
    let invoke = |server: &mut Server, session: &mut Session, now: f64, args: Value| {
        start(server, session, now, "invoke", args)
    };
    let mut now = 0.0;

    // answered
    for (result, expected) in [
        (Ok(()), json!({"outcome": "accepted"})),
        (
            Err("too fast".to_owned()),
            json!({"outcome": "rejected", "reason": "too fast"}),
        ),
    ] {
        let mut receiver = invoke(
            &mut server,
            &mut session,
            now,
            json!({"action": "set_speed", "args": {"speed": 2}}),
        );
        assert!(pending(&mut receiver));
        let proto::Request::Invoke(sent) = sim.sent.borrow().last().unwrap().clone();
        assert_eq!(sent.path, "set_speed");
        assert_eq!(
            sent.args,
            proto::Data::Record(vec![("speed".to_owned(), proto::Data::Float(2.0))])
        );
        sim.tell(Told::Message(proto::Message::ActionResult(
            proto::ActionResult {
                id: sent.id,
                result,
            },
        )));
        session.update(now);
        server.poll(&mut session, now);
        assert_eq!(answer(receiver).unwrap(), expected);
    }
    assert_eq!(sent(), 2);

    // unanswered
    now = 10.0;
    let mut receiver = invoke(
        &mut server,
        &mut session,
        now,
        json!({"action": "set_speed", "args": {"speed": 1}, "timeout_s": 1}),
    );
    server.poll(&mut session, 10.5);
    assert!(pending(&mut receiver));
    server.poll(&mut session, 11.1);
    assert_eq!(answer(receiver).unwrap(), json!({"outcome": "unanswered"}));
    assert_eq!(sent(), 3);

    // refused, nothing sent
    for (args, words) in [
        (json!({"action": "reboot"}), vec!["`confirmed: true`"]),
        (json!({"action": "calibrate"}), vec!["moving"]),
        (json!({"action": "dup"}), vec!["`source`"]),
        (
            json!({"action": "set_speed", "args": {"speed": 1, "x": 2}}),
            vec!["`x`", "speed"],
        ),
        (json!({"action": "set_speed"}), vec!["`speed`"]),
        (json!({"action": "nope"}), vec!["No action"]),
    ] {
        let refused = answer(invoke(&mut server, &mut session, now, args)).unwrap_err();
        assert!(words.iter().all(|word| refused.contains(word)), "{refused}");
        assert_eq!(sent(), 3);
    }
    invoke(
        &mut server,
        &mut session,
        now,
        json!({"action": "reboot", "confirmed": true}),
    );
    assert_eq!(sent(), 4);
    invoke(
        &mut server,
        &mut session,
        now,
        json!({"action": "dup", "source": "sim2"}),
    );
    assert_eq!((sim.sent.borrow().len(), sim2.sent.borrow().len()), (4, 1));

    // a timeout cut to the cap tells so
    let args = json!({"action": "set_speed", "args": {"speed": 1}, "timeout_s": 900});
    let receiver = invoke(&mut server, &mut session, now, args);
    server.poll(&mut session, now + 601.0);
    assert_eq!(
        answer(receiver).unwrap(),
        json!({"outcome": "unanswered", "notes": ["timeout_s 900 cut to 600"]})
    );
}

#[test]
fn an_invoke_is_not_answered_with_the_outcome_of_a_later_one() {
    // verifies REQ_LIB_MCP_INVOKE
    let mut server = server();
    let (mut session, sim) = connected("sim", true);
    (session.inbox("sim", 0.0)).actions(&[proto::ActionDescriptor {
        params: vec![param("speed")],
        ..action("set_speed", vec![])
    }]);
    let [first, second] = [100, 1].map(|speed| {
        let args = json!({"action": "set_speed", "args": {"speed": speed}});
        send(&server, "invoke", args)
    });
    server.poll(&mut session, 0.0);
    let sent = sim.sent.borrow().clone();
    assert_eq!(sent.len(), 2);
    for (request, result) in sent.iter().zip([Err("too fast".to_owned()), Ok(())]) {
        let proto::Request::Invoke(proto::Invocation { id, .. }) = *request;
        let result = proto::ActionResult { id, result };
        sim.tell(Told::Message(proto::Message::ActionResult(result)));
    }
    session.update(0.1);
    server.poll(&mut session, 0.1);
    let replaced = answer(first).unwrap_err();
    assert!(replaced.contains("not known"), "{replaced}");
    assert_eq!(answer(second).unwrap(), json!({"outcome": "accepted"}));
}

#[test]
fn invoke_and_wait_need_a_recording() {
    // verifies REQ_LIB_MCP_NEEDS_RECORDING
    let mut server = server();
    let (mut session, source) = connected("sim", false);
    session
        .inbox("sim", 0.0)
        .actions(&[action("reboot", vec![])]);
    for (tool, args) in [
        ("invoke", json!({"action": "reboot"})),
        (
            "wait",
            json!({"condition": {"log": {"pattern": "x"}}, "timeout_s": 1}),
        ),
    ] {
        let refused = error(&mut server, &mut session, tool, args);
        assert!(refused.contains("`record`"), "{refused}");
    }
    assert!(source.sent.borrow().is_empty());
    assert!(!session.recording);
}

#[test]
fn wait_answers_hits_and_timeouts() {
    // verifies REQ_LIB_MCP_WAIT
    let mut server = server();
    let mut session = Session::recording_from_start();
    let wait =
        |condition: Value, timeout_s: f64| json!({"condition": condition, "timeout_s": timeout_s});
    for i in 0..=3 {
        session.inbox("sim", 0.0).sample(i * S, "x", i as f64);
    }
    let mut receiver = start(
        &mut server,
        &mut session,
        0.0,
        "wait",
        json!({
            "condition": {"crosses": {"path": "x", "level": 5.5, "edge": "rising"}},
            "timeout_s": 10, "before_s": 2,
        }),
    );
    assert!(pending(&mut receiver));
    for i in 4..=10 {
        session.inbox("sim", 0.0).sample(i * S, "x", i as f64);
    }
    server.poll(&mut session, 0.0);
    let hit = answer(receiver).unwrap();
    assert_eq!((&hit["hit"], &hit["t"]), (&json!(true), &json!(6.0)));
    assert_eq!(hit["window"]["points"].as_array().unwrap().len(), 7);
    assert_eq!(hit["window"]["points"][0], json!([4.0, 4.0]));

    // a state that holds already
    let mut session = Session::recording_from_start();
    session.inbox("sim", 0.0).sample(0, "mode", false);
    session.inbox("sim", 0.0).sample(S, "mode", true);
    let args = wait(json!({"equals": {"path": "mode", "state": true}}), 5.0);
    let hit = read(&mut server, &mut session, "wait", args);
    assert_eq!(hit["t"], json!(1.0));
    assert_eq!(hit["window"]["changes"], json!([[0.0, false], [1.0, true]]));

    // a log record
    let mut session = Session::recording_from_start();
    for i in 1..=15 {
        session
            .inbox("sim", 0.0)
            .log(i * S, "log", 2, &format!("tick {i}"));
    }
    let args = wait(json!({"log": {"pattern": "hot"}}), 5.0);
    let mut receiver = start(&mut server, &mut session, 0.0, "wait", args);
    assert!(pending(&mut receiver));
    session.inbox("sim", 0.0).log(16 * S, "log", 2, "too hot");
    server.poll(&mut session, 0.0);
    let hit = answer(receiver).unwrap();
    assert_eq!(hit["t"], json!(15.0));
    let records = hit["window"]["records"].as_array().unwrap();
    assert_eq!(records.len(), 11);
    assert_eq!(records[0]["message"], "tick 6");
    assert_eq!(records[0]["t"], json!(5.0));
    assert_eq!(records[10]["message"], "too hot");

    // timeouts, also cut
    let never = json!({"crosses": {"path": "x", "level": 100, "edge": "rising"}});
    for (timeout_s, early, late, notes) in [
        (2.0, 1.0, 2.1, json!(null)),
        (900.0, 599.0, 600.5, json!(["timeout_s 900 cut to 600"])),
    ] {
        let mut receiver = start(
            &mut server,
            &mut session,
            0.0,
            "wait",
            wait(never.clone(), timeout_s),
        );
        server.poll(&mut session, early);
        assert!(pending(&mut receiver));
        server.poll(&mut session, late);
        let miss = answer(receiver).unwrap();
        assert_eq!((&miss["hit"], &miss["notes"]), (&json!(false), &notes));
    }
    let refused = error(
        &mut server,
        &mut session,
        "wait",
        wait(json!({"log": {"pattern": "("}}), 1.0),
    );
    assert!(refused.contains("pattern"), "{refused}");

    // a whole array never crosses nor equals; its elements may, also before they arrive
    (session.inbox("sim", 0.0)).sample(20 * S, "acc", [1.0, 2.0]);
    for condition in [
        json!({"crosses": {"path": "acc", "level": 5, "edge": "rising"}}),
        json!({"equals": {"path": "acc", "state": 5}}),
    ] {
        // verifies REQ_LIB_MCP_ERRORS
        let refused = error(&mut server, &mut session, "wait", wait(condition, 1.0));
        assert!(refused.contains("acc[0]"), "{refused}");
    }
    for path in ["acc[0]", "later"] {
        let args = wait(json!({"equals": {"path": path, "state": 5}}), 1.0);
        let mut receiver = start(&mut server, &mut session, 0.0, "wait", args);
        assert!(pending(&mut receiver), "{path}");
    }
}

#[test]
fn a_log_wait_window_merges_the_records_of_all_paths() {
    // verifies REQ_LIB_MCP_WAIT
    let mut server = server();
    let mut session = Session::recording_from_start();
    let args = json!({"condition": {"log": {"pattern": "tick 15"}}, "timeout_s": 5});
    let receiver = start(&mut server, &mut session, 0.0, "wait", args);
    for i in 1..=15 {
        let path = if i % 2 == 0 { "a" } else { "b" };
        session
            .inbox("sim", 0.0)
            .log(i * S, path, 2, &format!("tick {i}"));
    }
    server.poll(&mut session, 0.0);
    let hit = answer(receiver).unwrap();
    let records = hit["window"]["records"].as_array().unwrap();
    let messages: Vec<_> = records
        .iter()
        .map(|r| r["message"].as_str().unwrap())
        .collect();
    let want: Vec<String> = (5..=15).map(|i| format!("tick {i}")).collect();
    assert_eq!(messages, want);
}

#[test]
fn a_pending_wait_ends_when_recording_stops() {
    // verifies REQ_LIB_MCP_NEEDS_RECORDING
    let mut server = server();
    let mut session = Session::recording_from_start();
    let args = json!({"condition": {"log": {"pattern": "never"}}, "timeout_s": 100});
    let receiver = start(&mut server, &mut session, 0.0, "wait", args);
    session.set_recording(false, true);
    server.poll(&mut session, 1.0);
    let refused = answer(receiver).unwrap_err();
    assert!(refused.contains("`record`"), "{refused}");
}

#[test]
fn a_pending_wait_blocks_no_call_and_is_dropped_when_cancelled() {
    // verifies REQ_LIB_MCP_PENDING
    let mut server = server();
    let mut session = Session::recording_from_start();
    session.inbox("sim", 0.0).sample(0, "x", 0.0);
    let args = json!({"condition": {"log": {"pattern": "never"}}, "timeout_s": 100});
    let mut waiting = start(&mut server, &mut session, 0.0, "wait", args);
    assert_eq!(server.pending.len(), 1);
    read(&mut server, &mut session, "status", json!({}));
    assert!(pending(&mut waiting));
    drop(waiting);
    server.poll(&mut session, 1.0);
    assert!(server.pending.is_empty());
}

#[test]
fn record_and_open_recording() {
    // verifies REQ_LIB_MCP_OPEN, REQ_LIB_MCP_RECORD, REQ_MEM_MCP
    let mut server = server();
    let (mut session, source) = connected("sim", false);
    session.inbox("old", 0.0).sample(0, "old", 1.0);
    let path = temp("record.blip");
    let path_arg = path.to_str().unwrap();
    let refused = error(
        &mut server,
        &mut session,
        "record",
        json!({"on": true, "path": path_arg}),
    );
    assert!(refused.contains("on: false"), "{refused}");
    assert_eq!(
        read(&mut server, &mut session, "record", json!({"on": true})),
        json!({"recording": true})
    );
    assert!(session.store.time_span().is_none());
    for i in 1..=3 {
        session.inbox("sim", 0.0).sample(i * S, "x", i as f64);
    }
    let saved = read(
        &mut server,
        &mut session,
        "record",
        json!({"on": false, "path": path_arg}),
    );
    assert_eq!(saved["messages"], session.recorder.messages());
    assert_eq!(
        (&saved["recording"], &saved["path"]),
        (&json!(false), &json!(path_arg))
    );
    assert!(path.exists() && !session.is_unsaved());
    // saved over on a full disk, the old file stays
    #[cfg(target_os = "linux")]
    {
        let beside = path.with_added_extension("saving");
        std::os::unix::fs::symlink("/dev/full", &beside).unwrap();
        let args = json!({"on": false, "path": path_arg});
        let refused = error(&mut server, &mut session, "record", args);
        assert!(refused.contains("Cannot write"), "{refused}");
    }

    let mut fresh: Session = Session::default();
    let opened = read(
        &mut server,
        &mut fresh,
        "open_recording",
        json!({"path": path_arg}),
    );
    assert_eq!(
        (&opened["messages"], &opened["span"]),
        (&saved["messages"], &json!([0.0, 2.0]))
    );
    let x = read(&mut server, &mut fresh, "read_trace", json!({"path": "x"}));
    assert_eq!(x["samples"], 3);
    let default = crate::store::MemoryStore::DEFAULT_MEMORY_LIMIT;
    let idle: Session = Session::default();
    assert_eq!(
        (fresh.store.memory_limit(), idle.store.memory_limit()),
        (default, default)
    );

    // the limit an application set stays
    session.store.set_memory_limit(1 << 20);
    read(
        &mut server,
        &mut session,
        "open_recording",
        json!({"path": path_arg}),
    );
    assert_eq!(session.store.memory_limit(), 1 << 20);
    assert!(*source.closed.borrow());
    assert_eq!(session.sources().count(), 0);

    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..bytes.len() - 8]).unwrap();
    let cut = read(
        &mut server,
        &mut fresh,
        "open_recording",
        json!({"path": path_arg}),
    );
    assert!(cut.get("problem").is_some());
    std::fs::write(&path, "{}").unwrap();
    let before = read(&mut server, &mut fresh, "status", json!({}));
    assert!(
        error(
            &mut server,
            &mut fresh,
            "open_recording",
            json!({"path": path_arg})
        )
        .contains("cannot be opened")
    );
    assert_eq!(read(&mut server, &mut fresh, "status", json!({})), before);
    std::fs::remove_file(&path).unwrap();

    let mut idle: Session = Session::default();
    assert!(error(&mut server, &mut idle, "record", json!({"on": true})).contains("`connect`"));
}
