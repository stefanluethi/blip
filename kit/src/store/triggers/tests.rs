use super::*;
use crate::store::MemoryStore;
use crate::store::recording::FileReader;
use crate::store::session::Session;
use crate::store::testing::{receive, record, sample};
use proto::Data;

fn feed(store: &mut MemoryStore, messages: &[proto::Message]) {
    for message in messages {
        receive(store, "", message);
    }
}

fn fed(messages: &[proto::Message]) -> MemoryStore {
    let mut store = MemoryStore::default();
    feed(&mut store, messages);
    store
}

/// Samples of floats at `path`, a null for NaN.
fn floats(path: &str, samples: &[(u64, f64)]) -> Vec<proto::Message> {
    let data = |value: f64| match value.is_nan() {
        true => Data::Null,
        false => Data::Float(value),
    };
    (samples.iter())
        .map(|&(t, value)| sample(t, path, data(value)))
        .collect()
}

fn crosses(path: &str, level: f64, edge: Edge) -> Condition {
    Condition::Crosses {
        path: path.to_owned(),
        level,
        edge,
    }
}

#[test]
fn a_trigger_sees_only_what_arrives_after_its_start() {
    // verifies REQ_LIB_TRIGGERS
    let mut store = fed(&floats("x", &[(10, 0.0)]));
    let mut trigger = Trigger::new(crosses("x", 2.0, Edge::Rising), 10);
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &floats("x", &[(20, 1.0)]));
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &floats("x", &[(30, 3.0)]));
    assert_eq!(trigger.check(&store), Some(30));

    // data of another path ahead in time does not hide a late sample of the watched one
    let mut store = fed(&floats("x", &[(10, 0.0)]));
    let mut trigger = Trigger::new(crosses("x", 2.0, Edge::Rising), 10);
    feed(&mut store, &floats("y", &[(50, 1.0)]));
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &floats("x", &[(30, 3.0)]));
    assert_eq!(trigger.check(&store), Some(30));

    let mut session = Session::recording_from_start();
    session.inbox("t", 0.0).samples(
        "x",
        crate::store::Times::Each(&[10, 20, 30]),
        [0.0, 1.0, 3.0],
    );
    let mut reader = FileReader::new(session.recorder.to_file()).unwrap();
    let mut loaded = MemoryStore::default();
    while !reader.read(|| true, &mut loaded) {}
    let mut trigger = Trigger::new(crosses("x", 2.0, Edge::Rising), 10);
    assert_eq!(trigger.check(&loaded), Some(30));
}

#[test]
fn crossing_a_level() {
    // verifies REQ_LIB_TRIGGER_CROSS, REQ_LIB_QUERY_FIND
    type Row<'a> = (&'a [(u64, f64)], f64, Edge, u64, Option<u64>);
    let rows: &[Row<'_>] = &[
        (
            &[(10, 0.), (20, 1.), (30, 2.), (40, 3.), (50, 4.)],
            2.5,
            Edge::Rising,
            10,
            Some(40),
        ),
        (
            &[(10, 0.), (20, 1.), (30, 2.), (40, 1.), (50, 0.)],
            2.0,
            Edge::Rising,
            10,
            Some(30),
        ),
        (
            &[(10, 0.), (20, 1.), (30, 2.), (40, 1.), (50, 0.)],
            2.5,
            Edge::Rising,
            10,
            None,
        ),
        (
            &[(10, 4.), (20, 3.), (30, 2.), (40, 1.), (50, 0.)],
            1.5,
            Edge::Falling,
            10,
            Some(40),
        ),
        (
            &[(10, 5.), (20, 4.), (30, 1.), (40, 3.)],
            2.0,
            Edge::Rising,
            10,
            Some(40),
        ),
        (&[(10, 1.), (20, 3.)], 2.0, Edge::Rising, 15, Some(20)),
        (&[(10, 0.), (20, 5.)], 2.0, Edge::Rising, 20, None),
        // a null crosses nothing, also when it is the last sample before the start
        (
            &[(10, 1.), (20, f64::NAN), (30, 3.)],
            2.0,
            Edge::Rising,
            10,
            Some(30),
        ),
        (
            &[(10, 1.), (20, f64::NAN), (30, 3.)],
            2.0,
            Edge::Rising,
            20,
            Some(30),
        ),
    ];
    for (samples, level, edge, from, expected) in rows {
        let store = fed(&floats("x", samples));
        let mut trigger = Trigger::new(crosses("x", *level, *edge), *from);
        assert_eq!(trigger.check(&store), *expected, "{samples:?} {level}");
    }
    let array = |a: f64, b: f64| Data::Array(vec![Data::Float(a), Data::Float(b)]);
    let store = fed(&[
        sample(10, "a", array(0., 0.)),
        sample(20, "a", array(0., 5.)),
    ]);
    // an element crosses, a whole array does not
    for (path, expected) in [("a[1]", Some(20)), ("a", None)] {
        let mut trigger = Trigger::new(crosses(path, 2.0, Edge::Rising), 10);
        assert_eq!(trigger.check(&store), expected, "{path}");
    }
}

#[test]
fn a_trace_equals_a_state() {
    // verifies REQ_LIB_TRIGGER_EQUALS, REQ_LIB_QUERY_FIND
    let mut messages = floats("x", &[(10, 0.), (20, 1.), (30, 2.)]);
    messages.extend([
        sample(10, "b", Data::Bool(false)),
        sample(20, "b", Data::Bool(true)),
        sample(10, "s", Data::String("idle".into())),
        sample(20, "s", Data::String("run".into())),
        sample(10, "i", Data::Int(0)),
        sample(20, "i", Data::Int(1)),
        proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "i".into(),
            labels: [(0, "idle".to_owned()), (1, "run".to_owned())].into(),
            ..Default::default()
        }),
    ]);
    let store = fed(&messages);
    let number = |n: f64| State::Number(n);
    let text = |s: &str| State::Text(s.to_owned());
    let rows = [
        ("x", number(2.0), 10, Some(30)),
        ("b", number(1.0), 10, Some(20)),
        ("b", number(0.0), 10, Some(10)),
        ("s", text("run"), 10, Some(20)),
        ("i", text("run"), 10, Some(20)),
        ("i", text("idle"), 15, Some(15)),
        ("x", number(7.0), 10, None),
        // a number without labels is no text, a text no number
        ("x", text("run"), 10, None),
        ("s", number(1.0), 10, None),
        ("none", number(1.0), 10, None),
    ];
    for (path, state, from, expected) in rows {
        let condition = Condition::Equals {
            path: path.to_owned(),
            state: state.clone(),
        };
        let mut trigger = Trigger::new(condition, from);
        assert_eq!(trigger.check(&store), expected, "{path} {state:?}");
    }
}

#[test]
fn a_log_record_matches() {
    // verifies REQ_LIB_TRIGGER_LOG
    use proto::level::{ERROR, INFO, WARN};
    let store = fed(&[
        record(10, "a", INFO, "boot done"),
        record(20, "a", WARN, "temp high"),
        record(30, "b", ERROR, "temp high"),
        record(40, "a", INFO, "temp high"),
    ]);
    let rows = [
        ("temp", None, None, 10, Some(20)),
        ("boot", None, None, 15, None),
        ("temp", Some("b"), None, 10, Some(30)),
        ("temp", None, Some(LogLevel::Error), 10, Some(30)),
        ("^temp h", Some("a"), Some(LogLevel::Info), 25, Some(40)),
    ];
    for (pattern, path, min_level, from, expected) in rows {
        let condition = Condition::Log {
            pattern: regex::Regex::new(pattern).unwrap(),
            path: path.map(str::to_owned),
            min_level,
        };
        let mut trigger = Trigger::new(condition, from);
        assert_eq!(trigger.check(&store), expected, "{pattern} {path:?}");
    }
}

#[test]
fn a_late_log_record_of_the_watched_path_matches() {
    // verifies REQ_LIB_TRIGGERS, REQ_LIB_TRIGGER_LOG
    use proto::level::INFO;
    let mut store = fed(&[record(10, "a", INFO, "boot done")]);
    let condition = Condition::Log {
        pattern: regex::Regex::new("temp").unwrap(),
        path: Some("a".to_owned()),
        min_level: None,
    };
    let mut trigger = Trigger::new(condition, 10);
    feed(&mut store, &[record(50, "b", INFO, "other")]);
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &[record(30, "a", INFO, "temp high")]);
    assert_eq!(trigger.check(&store), Some(30));
}

#[test]
fn a_late_record_of_another_log_path_matches_without_a_path() {
    // verifies REQ_LIB_TRIGGER_LOG
    use proto::level::INFO;
    let mut store = fed(&[record(10, "a", INFO, "boot done")]);
    let condition = Condition::Log {
        pattern: regex::Regex::new("temp").unwrap(),
        path: None,
        min_level: None,
    };
    let mut trigger = Trigger::after_now(condition, &store);
    feed(&mut store, &[record(50, "a", INFO, "other")]);
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &[record(30, "b", INFO, "temp high")]);
    assert_eq!(trigger.check(&store), Some(30));
}

#[test]
fn a_new_log_path_is_scanned_from_its_start_without_a_path() {
    // verifies REQ_LIB_TRIGGER_LOG
    use proto::level::INFO;
    let mut store = fed(&[record(50, "a", INFO, "boot done")]);
    let condition = Condition::Log {
        pattern: regex::Regex::new("temp").unwrap(),
        path: None,
        min_level: None,
    };
    let mut trigger = Trigger::after_now(condition, &store);
    feed(&mut store, &[record(30, "b", INFO, "temp high")]);
    assert_eq!(trigger.check(&store), Some(30));
}

#[test]
fn what_arrives_at_the_newest_time_already_looked_at_matches() {
    // verifies REQ_LIB_TRIGGERS, REQ_LIB_TRIGGER_CROSS, REQ_LIB_TRIGGER_EQUALS
    // verifies REQ_LIB_TRIGGER_LOG
    let log = |path: Option<&str>| Condition::Log {
        pattern: regex::Regex::new("hot").unwrap(),
        path: path.map(str::to_owned),
        min_level: None,
    };
    let logs = |records: &[(u64, &str)]| -> Vec<_> {
        (records.iter())
            .map(|&(t, text)| record(t, "log", proto::level::INFO, text))
            .collect()
    };
    let rising = || crosses("x", 2.0, Edge::Rising);
    let falling = || crosses("x", 2.0, Edge::Falling);
    // what is there at the start, then what arrives between the checks
    type Row = (Condition, Vec<proto::Message>, Vec<Vec<proto::Message>>);
    let mut rows: Vec<(Row, Option<u64>)> = vec![];
    for path in [None, Some("log")] {
        rows.extend([
            // the record that matched before the start is none that arrives
            (
                (log(path), logs(&[(10, "hot")]), vec![logs(&[(10, "a")])]),
                None,
            ),
            (
                (log(path), logs(&[(10, "a")]), vec![logs(&[(10, "hot")])]),
                Some(10),
            ),
            (
                (
                    log(path),
                    logs(&[(10, "a")]),
                    vec![logs(&[(20, "b")]), logs(&[(20, "hot")])],
                ),
                Some(20),
            ),
            // records without a time get the newest one, here all that of the first
            (
                (
                    log(path),
                    floats("x", &[(10, 0.0)]),
                    vec![logs(&[(0, "a")]), logs(&[(0, "hot")])],
                ),
                Some(10),
            ),
        ]);
    }
    let x = |samples: &[(u64, f64)]| floats("x", samples);
    rows.extend([
        ((rising(), x(&[(10, 0.0)]), vec![x(&[(10, 3.0)])]), Some(10)),
        (
            (
                rising(),
                x(&[(10, 0.0)]),
                vec![x(&[(20, 1.0)]), x(&[(20, 3.0)])],
            ),
            Some(20),
        ),
        // each sample is looked at once: 3 after 0 at the time 10 crossed before the start
        (
            (
                rising(),
                x(&[(10, 0.0), (10, 3.0)]),
                vec![x(&[(10, 4.0)]), x(&[(10, 5.0)])],
            ),
            None,
        ),
        // the first samples of a trace, at the start of the clock
        ((falling(), vec![], vec![x(&[(0, 1.0), (0, 3.0)])]), None),
        (
            (rising(), vec![], vec![x(&[(0, 1.0)]), x(&[(0, 3.0)])]),
            Some(0),
        ),
    ]);
    let one = || Condition::Equals {
        path: "x".to_owned(),
        state: State::Number(1.0),
    };
    rows.push((
        (
            one(),
            x(&[(10, 0.0)]),
            vec![x(&[(20, 0.0)]), x(&[(20, 1.0)])],
        ),
        Some(20),
    ));
    for ((condition, before, arriving), expected) in rows {
        let what = format!("{condition:?} {before:?} {arriving:?}");
        let mut store = fed(&before);
        let mut trigger = Trigger::after_now(condition, &store);
        let mut hit = trigger.check(&store);
        for messages in arriving {
            assert_eq!(hit, None, "{what}");
            feed(&mut store, &messages);
            hit = trigger.check(&store);
        }
        assert_eq!(hit, expected, "{what}");
    }
}

#[test]
fn a_trigger_goes_on_after_a_drop() {
    // verifies REQ_MEM_CONSISTENT
    let mut store = fed(&floats("x", &[(10, 1.0), (20, 5.0), (30, 5.0)]));
    let mut trigger = Trigger::new(crosses("x", 6.0, Edge::Rising), 10);
    assert_eq!(trigger.check(&store), None);
    // drops what is before the newest time
    store.set_memory_limit(1);
    assert_eq!(store.dropped_before(), Some(30));
    assert_eq!(trigger.check(&store), None);
    feed(&mut store, &floats("x", &[(40, 7.0)]));
    assert_eq!(trigger.check(&store), Some(40));
}

#[test]
fn a_slow_trace_crosses_from_a_number_the_store_dropped() {
    // verifies REQ_LIB_TRIGGER_CROSS, REQ_MEM_CONSISTENT
    // the last sample of x before the start, and one at the start of a trigger from it
    for (x, from) in [((5, 1.0), 10), ((10, 1.0), 10)] {
        let mut store = fed(&floats("x", &[x]));
        feed(&mut store, &floats("y", &[(10, 0.0)]));
        let mut trigger = Trigger::new(crosses("x", 2.0, Edge::Rising), from);
        assert_eq!(trigger.check(&store), None);
        // a faster trace goes on, and the drop takes all of x
        feed(&mut store, &floats("y", &[(20, 0.0), (30, 0.0)]));
        store.set_memory_limit(1);
        assert_eq!(store.dropped_before(), Some(30));
        assert_eq!(trigger.check(&store), None);
        feed(&mut store, &floats("x", &[(40, 3.0)]));
        assert_eq!(trigger.check(&store), Some(40), "x at {}", x.0);
    }
}
