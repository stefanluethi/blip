use super::*;
use crate::store::session::Session;
use crate::store::testing::{
    action, block, fields, frame, hello, receive, receive_unrecorded, record, sample,
};
use crate::store::traces::Samples;

#[test]
fn paths_are_kept_as_the_outposts_send_them() {
    // verifies REQ_LIB_STORE_DECLARED
    let value = |path: &str| frame(&sample(1, path, proto::Data::Uint(1)));
    let log = |path: &str| frame(&record(1, path, 2, "hi"));
    let mut session = Session::recording_from_start();
    session.inbox("", 0.0).frame(&value("cpu"));
    session.inbox("a", 0.0).frame(&value("cpu"));
    session.inbox("b", 0.0).frame(&value("cpu"));
    session.inbox("b", 0.0).frame(&log("robot/arm"));
    session.inbox("b", 0.0).frame(&log(""));
    session.inbox("b", 0.0).frame(&log("motor"));
    let model = &session.store;
    // the same path from several outposts is one trace
    assert_eq!(model.traces.iter().count(), 1);
    assert_eq!(model.traces.times_of("cpu").len(), 3);
    assert_eq!(
        model.logs.get("robot/arm").unwrap().entries[0].message,
        "hi"
    );
    assert_eq!(
        model.logs.paths().collect::<Vec<_>>(),
        ["log/default", "motor", "robot/arm"]
    );
    assert_eq!(session.recorder.messages(), 6);
}

#[test]
fn activity_is_counted_per_bin_with_records_once() {
    // verifies REQ_LIB_STORE_DECLARED
    let imu = proto::Data::Record(
        [("x", 1.0), ("y", 2.0)]
            .into_iter()
            .map(|(name, x)| (name.to_owned(), proto::Data::Float(x)))
            .collect(),
    );
    let mut model = MemoryStore::default();
    for t in [0, 10, 19, 20, 39, 40] {
        receive(&mut model, "", &sample(t, "cpu", proto::Data::Uint(1)));
    }
    receive(&mut model, "", &sample(25, "imu", imu.clone()));
    receive(&mut model, "", &sample(35, "imu", imu));
    // of two paths, the first with a record after the bins of the second
    let log = |timestamp, path: &str, level| record(timestamp, path, level, "hi");
    for (timestamp, path, level) in [(5, "", 2), (30, "", 2), (2, "motor", 3), (15, "motor", 4)] {
        receive(&mut model, "", &log(timestamp, path, level));
    }
    let values =
        |activity: Vec<Activity>| -> Vec<u32> { activity.iter().map(|bin| bin.values).collect() };
    // [0, 20), [20, 40)
    let halves = model.activity(0, 20, 2);
    assert_eq!(values(halves.clone()), [3, 4]);
    assert_eq!(halves[0].logs, [0, 0, 1, 1, 1]);
    assert_eq!(halves[1].logs, [0, 0, 1, 0, 0]);
    let tens = model.activity(0, 10, 2);
    assert_eq!(tens[0].logs, [0, 0, 1, 1, 0]);
    assert_eq!(tens[1].logs, [0, 0, 0, 0, 1]);
    assert_eq!(values(model.activity(0, 10, 4)), [1, 2, 2, 2]);
    assert_eq!(values(model.activity(10, 10, 1)), [2]);
    assert!(model.activity(0, 10, 0).is_empty());

    // a record without a field of the first is dropped and does not count
    let partial = proto::Data::Record(
        [("y".to_owned(), proto::Data::Float(3.0))]
            .into_iter()
            .collect(),
    );
    receive(&mut model, "", &sample(45, "imu", partial));
    assert_eq!(values(model.activity(40, 10, 1)), [1]);
}

#[test]
fn actions_are_kept_with_their_source_and_answers_returned() {
    // verifies REQ_LIB_STORE_DECLARED
    let actions = proto::Message::Actions(vec![proto::ActionDescriptor {
        readback: Some("motor/rpm".to_owned()),
        ..action("motor/speed", vec![])
    }]);
    let result = proto::ActionResult {
        id: 3,
        result: Ok(()),
    };
    let mut model = MemoryStore::default();
    assert_eq!(receive(&mut model, "b", &actions), None);
    let speed = model.actions.announced("b", "motor/speed").unwrap();
    assert_eq!(speed.readback.as_deref(), Some("motor/rpm"));
    assert!(model.actions.announced("a", "motor/speed").is_none());
    let answer = proto::Message::ActionResult(result.clone());
    assert_eq!(receive(&mut model, "b", &answer), Some(result));
}

/// Measures how many messages a second the model takes in: scalars on 100 paths
/// and a record of a float, an array and a string.
#[test]
#[ignore = "a benchmark, run with `cargo test --release -p blip ingest -- --ignored --nocapture`"]
fn ingest_rate() {
    // verifies REQ_LIB_STORE_DECLARED
    let scalar = |timestamp: u64, path: &str| {
        frame(&sample(
            timestamp,
            path,
            proto::Data::Float(timestamp as f64 * 0.5),
        ))
    };
    let imu = |timestamp: u64| {
        frame(&sample(
            timestamp,
            "sensors/imu",
            proto::Data::Record(vec![
                ("t".to_owned(), proto::Data::Float(21.5)),
                (
                    "acc".to_owned(),
                    proto::Data::Array(vec![proto::Data::Float(0.1); 3]),
                ),
                ("mode".to_owned(), proto::Data::from("run")),
            ]),
        ))
    };
    let paths: Vec<String> = (0..100).map(|n| format!("cpu/core{n}")).collect();
    let frames: Vec<Vec<u8>> = (0..1_000_000u64)
        .map(|n| match n % 10 {
            0 => imu(n),
            _ => scalar(n, &paths[n as usize % 100]),
        })
        .collect();
    let mut session = Session::recording_from_start();
    let start = std::time::Instant::now();
    for frame in &frames {
        session.inbox("a", 0.0).frame(frame);
    }
    let model = &session.store;
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "{} messages in {seconds:.3} s: {:.0} messages/s",
        frames.len(),
        frames.len() as f64 / seconds
    );
    assert_eq!(
        model
            .traces
            .get("sensors/imu.mode")
            .unwrap()
            .timestamps
            .len(),
        100_000
    );
}

#[test]
fn the_origin_is_the_first_timestamp_a_target_sent() {
    // verifies REQ_LIB_STORE_DECLARED
    let log = |timestamp| record(timestamp, "", 2, "hi");
    let mut model = MemoryStore::default();
    // a record without a timestamp gets the wall clock, which is no origin
    receive(&mut model, "a", &log(0));
    assert_eq!(model.origin(), None);
    receive(
        &mut model,
        "a",
        &sample(5_000_000_000, "rpm", proto::Data::Uint(1)),
    );
    receive(&mut model, "a", &log(7_000_000_000));
    assert_eq!(model.origin(), Some(5_000_000_000));
}

#[test]
fn samples_of_another_time_base_than_the_origin_are_dropped() {
    // verifies REQ_LIB_STORE_DECLARED
    let utc = 1_700_000_000_000_000_000;
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "target",
        &sample(5_000_000_000, "rpm", proto::Data::Uint(1)),
    );
    // e.g. from a source with the time of its computer
    receive(&mut model, "pc", &sample(utc, "rpm", proto::Data::Uint(2)));
    receive(
        &mut model,
        "pc",
        &sample(utc, "pc/load", proto::Data::Uint(3)),
    );
    receive(&mut model, "pc", &record(utc, "", 2, "hi"));
    receive(
        &mut model,
        "target",
        &sample(6_000_000_000, "rpm", proto::Data::Uint(4)),
    );
    assert_eq!(model.time_span(), Some((5_000_000_000, 6_000_000_000)));
    assert_eq!(model.logs.paths().next(), None);
    assert!(model.traces.get("pc/load").is_none());

    // a record without a timestamp before any data has the wall clock, and moves to
    // the first timestamp in another time base
    model.clear();
    receive(&mut model, "target", &record(0, "", 2, "booting"));
    receive(
        &mut model,
        "target",
        &sample(2_000_000_000, "rpm", proto::Data::Uint(1)),
    );
    assert_eq!(model.logs.entries().next().unwrap().time, 2_000_000_000);
    assert_eq!(model.time_span(), Some((2_000_000_000, 2_000_000_000)));

    // cleared, the next sample sets the time base anew
    model.clear();
    receive(&mut model, "pc", &sample(utc, "rpm", proto::Data::Uint(5)));
    assert_eq!(model.time_span(), Some((utc, utc)));
}

fn announce(readback: &str) -> proto::Message {
    proto::Message::Actions(vec![proto::ActionDescriptor {
        readback: Some(readback.to_owned()),
        ..action("set", vec![])
    }])
}

fn readback_value(model: &MemoryStore, path: &str) -> Option<String> {
    let format = numbers::DisplayFormat::Default;
    Some(
        model
            .readback(path)?
            .1
            .value
            .format(&[], 4, None, format, None),
    )
}

#[test]
fn readbacks_are_kept_also_while_not_recording() {
    // verifies REQ_LIB_STORE_DECLARED
    let motor = |timestamp, speed| {
        let fields = vec![
            ("speed".to_owned(), proto::Data::Uint(speed)),
            ("state".to_owned(), proto::Data::from("run")),
        ];
        sample(timestamp, "motor", proto::Data::Record(fields))
    };
    let mut model = MemoryStore::default();
    receive_unrecorded(&mut model, "b", &announce("motor.speed"));
    receive_unrecorded(&mut model, "b", &motor(1, 10));
    receive_unrecorded(&mut model, "b", &motor(2, 12));
    receive_unrecorded(&mut model, "b", &sample(2, "rpm", proto::Data::Uint(3)));
    // only the latest value of the readback, the samples are dropped
    assert_eq!(readback_value(&model, "motor.speed").as_deref(), Some("12"));
    assert_eq!(model.readback("motor.speed").unwrap().1.time, 2);
    assert_eq!(model.readback_samples(Some("motor.speed")), 2);
    assert!(model.readback("rpm").is_none());
    assert_eq!(model.time_span(), None);

    // clearing the data keeps them and their counts
    model.clear();
    assert_eq!(readback_value(&model, "motor.speed").as_deref(), Some("12"));
    receive(&mut model, "b", &motor(3, 14));
    assert_eq!(readback_value(&model, "motor.speed").as_deref(), Some("14"));
    assert_eq!(model.readback_samples(Some("motor.speed")), 3);
}

#[test]
fn values_announced_as_readbacks_later_show() {
    // verifies REQ_LIB_STORE_DECLARED
    let mut model = MemoryStore::default();
    receive_unrecorded(
        &mut model,
        "b",
        &sample(1, "level", proto::Data::from("INFO")),
    );
    assert!(model.readback("level").is_none());
    receive_unrecorded(&mut model, "b", &announce("level"));
    assert_eq!(readback_value(&model, "level").as_deref(), Some("INFO"));
    // and no more once no action has it as its readback
    receive_unrecorded(&mut model, "b", &proto::Message::Actions(vec![]));
    assert!(model.readback("level").is_none());
}

#[test]
fn values_hold_their_fields_and_elements() {
    // verifies REQ_LIB_STORE_DECLARED
    use crate::store::actions::holds;
    assert!(holds("motor", "motor"));
    assert!(holds("motor", "motor.speed"));
    assert!(holds("adc", "adc[1]"));
    assert!(!holds("motor", "motors.speed"));
    assert!(!holds("motor.speed", "motor"));
}

#[test]
fn clearing_keeps_the_latest_units_and_actions_and_records_them_again() {
    // verifies REQ_LIB_STORE_DECLARED
    let unit = |unit: &str| {
        frame(&proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "rpm".to_owned(),
            unit: unit.to_owned(),
            ..Default::default()
        }))
    };
    let value = frame(&sample(1, "rpm", proto::Data::Uint(1)));
    let actions = frame(&proto::Message::Actions(vec![action(
        "motor/speed",
        vec![],
    )]));
    let mut session = Session::recording_from_start();
    session.inbox("a", 0.0).frame(&unit("rpm"));
    session.inbox("b", 0.0).frame(&actions);
    session.inbox("a", 0.0).frame(&value);
    session.inbox("a", 0.0).frame(&unit("1/min"));
    session.clear_data();
    let model = &session.store;

    assert_eq!(model.time_span(), None);
    assert_eq!(model.traces.unit("rpm"), Some("1/min"));
    assert!(model.actions.announced("b", "motor/speed").is_some());
    let mut recorded = vec![];
    recording::read_file(&session.recorder.to_file(), |source, frame| {
        recorded.push((source.to_owned(), frame.to_vec()));
    })
    .unwrap();
    assert_eq!(
        recorded,
        [("a".to_owned(), unit("1/min")), ("b".to_owned(), actions)]
    );
}

/// The timestamps and values of the numbers at `path`, as text to compare NaNs.
fn series_of(model: &MemoryStore, path: &str) -> (Vec<u64>, Vec<String>) {
    let numbers = model.traces.numbers_of(path).unwrap();
    let values = (numbers.iter()).map(|number| number.as_f64().to_string());
    (model.traces.times_of(path), values.collect())
}

/// Models that received the block, and its samples one by one.
fn block_and_samples(block: &proto::Samples) -> (MemoryStore, MemoryStore) {
    let (mut blocks, mut singles) = (MemoryStore::default(), MemoryStore::default());
    receive(&mut blocks, "a", &proto::Message::Samples(block.clone()));
    for sample in block.to_samples() {
        receive(&mut singles, "a", &proto::Message::Sample(sample));
    }
    (blocks, singles)
}

#[test]
fn blocks_give_the_traces_of_single_samples() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_PLOT
    use proto::Data::{Null, Uint};
    let adc = block(
        "adc",
        vec![Uint(1), Null, Uint(3)],
        proto::SampleTimes::Period {
            timestamp: 1000,
            period: 10,
        },
    );
    let (blocks, singles) = block_and_samples(&adc);
    let (timestamps, values) = series_of(&blocks, "adc");
    assert_eq!(timestamps, [1000, 1010, 1020]);
    assert_eq!(values, ["1", "NaN", "3"]);
    assert_eq!(series_of(&singles, "adc"), (timestamps, values));
    let record = |x, y| {
        proto::Data::Record(
            [("x", x), ("y", y)]
                .into_iter()
                .map(|(name, value)| (name.to_owned(), Uint(value)))
                .collect(),
        )
    };
    let imu = block(
        "imu",
        vec![record(1, 2), record(3, 4)],
        proto::SampleTimes::Each(vec![5, 7]),
    );
    let (blocks, singles) = block_and_samples(&imu);
    for path in ["imu.x", "imu.y"] {
        assert_eq!(series_of(&blocks, path), series_of(&singles, path));
        assert_eq!(series_of(&blocks, path).0, [5, 7]);
    }
}

#[test]
fn an_empty_block_gives_nothing() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_PLOT
    let empty = block(
        "adc",
        vec![],
        proto::SampleTimes::Period {
            timestamp: 1,
            period: 1,
        },
    );
    let mut model = MemoryStore::default();
    receive(&mut model, "a", &proto::Message::Samples(empty));
    assert!(model.traces.get("adc").is_none());
    assert_eq!(model.take_notices(), []);
    assert_eq!(model.time_span(), None);
}

#[test]
fn the_latest_value_of_a_block_is_its_last() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_PLOT
    use proto::Data::Uint;
    let mut model = MemoryStore::default();
    receive_unrecorded(&mut model, "a", &announce("adc"));
    let adc = block(
        "adc",
        vec![Uint(1), Uint(2), Uint(3)],
        proto::SampleTimes::Each(vec![1, 2, 3]),
    );
    receive_unrecorded(&mut model, "a", &proto::Message::Samples(adc));
    assert_eq!(readback_value(&model, "adc").as_deref(), Some("3"));
    assert_eq!(model.readback_samples(Some("adc")), 1);
}

#[test]
fn a_block_counts_once_for_readbacks() {
    // verifies REQ_LIB_STORE_DECLARED
    use proto::Data::Uint;
    let mut model = MemoryStore::default();
    receive(&mut model, "a", &announce("adc"));
    let adc = block(
        "adc",
        vec![Uint(1), Uint(2), Uint(3)],
        proto::SampleTimes::Each(vec![1, 2, 3]),
    );
    receive(&mut model, "a", &proto::Message::Samples(adc));
    assert_eq!(model.readback_samples(Some("adc")), 1);
    assert_eq!(readback_value(&model, "adc").as_deref(), Some("3"));
}

#[test]
fn a_declared_clock_decides_the_time_base() {
    // verifies REQ_CONN_TIMELINE, REQ_LIB_STORE_DECLARED, REQ_PROTO_TIME
    use proto::Clock;
    let uint = proto::Data::Uint(1);
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    receive(
        &mut model,
        "a",
        &sample(1_700_000_000_000_000_000, "rpm", uint.clone()),
    );
    assert_eq!(model.time_base(), Some(TimeBase::SinceBoot));
    assert!(model.traces.get("rpm").is_some());

    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Epoch))),
    );
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
    receive(&mut model, "a", &sample(5_000_000_000, "rpm", uint.clone()));
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
    assert!(model.traces.get("rpm").is_some());

    // without a Hello the value guesses
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &sample(999_999_999_999_999_999, "rpm", uint.clone()),
    );
    assert_eq!(model.time_base(), Some(TimeBase::SinceBoot));
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &sample(1_000_000_000_000_000_000, "rpm", uint.clone()),
    );
    assert_eq!(model.time_base(), Some(TimeBase::Unix));

    // a Hello without a clock replaces the one with it, so the source is guessed again
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, None)),
    );
    receive(
        &mut model,
        "a",
        &sample(1_700_000_000_000_000_000, "rpm", uint),
    );
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
}

#[test]
fn different_clocks_share_the_utc_axis() {
    // verifies REQ_CONN_TIMELINE, REQ_LIB_STORE_DECLARED
    use proto::Clock;
    let uint = proto::Data::Uint(1);
    let notice = (
        Level::Warning,
        "Connections send different clocks: blip shows the time of day and drops the data \
         timed since boot"
            .to_owned(),
    );
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    receive(&mut model, "a", &sample(5_000_000_000, "rpm", uint.clone()));
    receive(&mut model, "a", &sample(6_000_000_000, "rpm", uint.clone()));
    receive(&mut model, "a", &record(5_000_000_000, "", 2, "hi"));
    assert!(model.take_notices().is_empty());
    receive(
        &mut model,
        "b",
        &proto::Message::Hello(hello(1, None, Some(Clock::Epoch))),
    );
    assert_eq!(model.time_span(), None);
    assert!(model.traces.get("rpm").is_none());
    assert_eq!(model.logs.paths().next(), None);
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
    assert_eq!(model.take_notices(), [notice]);

    receive(&mut model, "a", &sample(7_000_000_000, "rpm", uint.clone()));
    assert!(model.traces.get("rpm").is_none());
    receive(
        &mut model,
        "b",
        &sample(1_700_000_000_000_000_000, "temp", uint.clone()),
    );
    assert!(model.traces.get("temp").is_some());
    receive(
        &mut model,
        "b",
        &proto::Message::Hello(hello(1, None, Some(Clock::Epoch))),
    );
    assert!(model.take_notices().is_empty());

    // a new recording starts with the Hellos, without a notice
    model.clear();
    assert!(model.take_notices().is_empty());
    assert_eq!(model.time_base(), Some(TimeBase::Unix));

    // the same clock twice is no conflict
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    receive(
        &mut model,
        "b",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    assert!(model.take_notices().is_empty());

    // the first sample sets the axis as its Hello declares
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(Clock::Boot))),
    );
    receive(
        &mut model,
        "a",
        &sample(1_700_000_000_000_000_000, "rpm", uint),
    );
    assert_eq!(model.time_base(), Some(TimeBase::SinceBoot));
}

#[test]
fn a_record_at_0_follows_the_newest_data() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_PROTO_LEVELS, REQ_PROTO_LOG_NOW
    let mut model = MemoryStore::default();
    receive(
        &mut model,
        "a",
        &sample(7_000_000_000, "rpm", proto::Data::Uint(1)),
    );
    receive(&mut model, "a", &record(0, "", 2, "hi"));
    assert_eq!(model.logs.entries().next().unwrap().time, 7_000_000_000);
}

#[test]
fn a_record_at_0_without_data_shows_the_time_of_day() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_PROTO_LEVELS, REQ_PROTO_LOG_NOW
    let mut model = MemoryStore::default();
    receive(&mut model, "a", &record(0, "", 2, "hi"));
    assert!(model.logs.entries().next().unwrap().time >= 1_000_000_000_000_000_000);
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
}

#[test]
fn the_store_takes_typed_input() {
    // verifies REQ_LIB_STORE_DECLARED
    let action = proto::ActionDescriptor {
        readback: Some("rpm".to_owned()),
        ..action("set", vec![])
    };
    let metadata = proto::TraceMetadata {
        path: "rpm".to_owned(),
        unit: "rpm".to_owned(),
        ..Default::default()
    };
    let mut rows = value::RowsBuf::default();
    for n in [1u64, 2, 3] {
        rows.push_with(|to| to.uint(n));
    }
    let one = |n: u64| value::Value::from(&proto::Data::Uint(n));
    let mut model = MemoryStore::default();
    model.ingest("a", Input::Clock(Some(TimeBase::SinceBoot)));
    model.ingest("a", Input::Metadata(&metadata));
    model.ingest("a", Input::Actions(&[action]));
    model.ingest(
        "a",
        Input::Sample {
            timestamp: 10,
            path: "rpm",
            value: one(5).as_ref(),
        },
    );
    model.ingest(
        "a",
        Input::Samples {
            path: "adc",
            times: Times::Period {
                timestamp: 20,
                period: 5,
            },
            values: rows.rows(),
        },
    );
    model.ingest(
        "a",
        Input::Log {
            timestamp: 30,
            path: "motor",
            level: proto::level::WARN,
            message: "hot",
        },
    );
    model.ingest(
        "a",
        Input::Latest {
            timestamp: 40,
            path: "rpm",
            value: one(7).as_ref(),
        },
    );
    assert_eq!(model.traces.times_of("rpm").len(), 1);
    assert_eq!(model.traces.times_of("adc"), [20, 25, 30]);
    assert_eq!(model.logs.entries().count(), 1);
    assert_eq!(model.traces.unit("rpm"), Some("rpm"));
    assert_eq!(readback_value(&model, "rpm").as_deref(), Some("7"));
    assert_eq!(model.readback_samples(Some("rpm")), 2);
    assert_eq!(model.time_base(), Some(TimeBase::SinceBoot));
}

#[test]
fn clearing_keeps_what_describes_the_sources() {
    // verifies REQ_LIB_STORE_DECLARED
    let action = proto::ActionDescriptor {
        readback: Some("rpm".to_owned()),
        ..action("set", vec![])
    };
    let metadata = proto::TraceMetadata {
        path: "rpm".to_owned(),
        unit: "rpm".to_owned(),
        ..Default::default()
    };
    let five = value::Value::from(&proto::Data::Uint(5));
    let mut model = MemoryStore::default();
    model.ingest("a", Input::Clock(Some(TimeBase::Unix)));
    model.ingest("a", Input::Metadata(&metadata));
    model.ingest("a", Input::Actions(&[action]));
    model.ingest(
        "a",
        Input::Sample {
            timestamp: 1_700_000_000_000_000_000,
            path: "rpm",
            value: five.as_ref(),
        },
    );
    model.clear();
    assert_eq!(model.time_span(), None);
    assert_eq!(model.traces.unit("rpm"), Some("rpm"));
    assert!(model.actions.announced("a", "set").is_some());
    assert_eq!(model.time_base(), Some(TimeBase::Unix));
    assert_eq!(readback_value(&model, "rpm").as_deref(), Some("5"));
}

/// The paths of the traces `model` lists, each with whether it is declared.
fn listed(model: &MemoryStore) -> Vec<(&str, bool)> {
    (model.all_traces())
        .map(|trace| (trace.path, trace.kind == TraceKind::Declared))
        .collect()
}

#[test]
fn metadata_declares_a_trace_until_its_first_sample() {
    // verifies REQ_LIB_STORE_DECLARED
    let metadata = |path: &str, unit: &str| proto::TraceMetadata {
        path: path.to_owned(),
        unit: unit.to_owned(),
        ..Default::default()
    };
    let sample = |model: &mut MemoryStore, timestamp, path| {
        let one = value::Value::from(&proto::Data::Float(1.0));
        let value = one.as_ref();
        (model).ingest(
            "a",
            Input::Sample {
                timestamp,
                path,
                value,
            },
        );
    };
    let mut model = MemoryStore::default();
    model.ingest("a", Input::Clock(Some(TimeBase::SinceBoot)));
    sample(&mut model, 1, "motor/amp");
    let version = model.paths_version();
    model.ingest("a", Input::Metadata(&metadata("motor/volt", "V")));
    assert_ne!(model.paths_version(), version);
    // in the order of the paths, with no samples and no times, and its metadata
    assert_eq!(listed(&model), [("motor/amp", false), ("motor/volt", true)]);
    let volt = model.trace("motor/volt").unwrap();
    assert_eq!((volt.kind, volt.samples), (TraceKind::Declared, 0));
    let raw = from("motor/volt")
        .range(0, u64::MAX)
        .raw(10)
        .of(&model)
        .data;
    assert_eq!(raw.map(|rows| rows.samples), Some(vec![]));
    assert_eq!(model.unit("motor/volt"), Some("V"));
    // repeated or updated metadata leaves the paths as they are
    let version = model.paths_version();
    model.ingest("a", Input::Metadata(&metadata("motor/volt", "V")));
    model.ingest("a", Input::Metadata(&metadata("motor/volt", "mV")));
    assert_eq!(model.paths_version(), version);

    // the first sample makes it an ordinary trace, listed once
    sample(&mut model, 2, "motor/volt");
    assert_eq!(
        listed(&model),
        [("motor/amp", false), ("motor/volt", false)]
    );
    // metadata with only a path removes a declared trace, not one with samples
    model.ingest("a", Input::Metadata(&metadata("motor/temp", "°C")));
    let version = model.paths_version();
    for path in ["motor/temp", "motor/volt"] {
        model.ingest("a", Input::Metadata(&metadata(path, "")));
    }
    assert_ne!(model.paths_version(), version);
    assert_eq!(
        listed(&model),
        [("motor/amp", false), ("motor/volt", false)]
    );

    // Clear and an epoch Hello keep the metadata, which declares the traces again
    model.ingest("a", Input::Metadata(&metadata("motor/amp", "A")));
    model.clear();
    assert_eq!(listed(&model), [("motor/amp", true)]);
    sample(&mut model, 3, "motor/amp");
    model.ingest("b", Input::Clock(Some(TimeBase::Unix)));
    assert_eq!(model.time_span(), None);
    assert_eq!(listed(&model), [("motor/amp", true)]);
    // a reset drops it
    Ingest::reset(&mut model);
    assert_eq!(listed(&model), []);
}

fn put(model: &mut MemoryStore, timestamp: u64, path: &str, data: impl Into<proto::Data>) {
    receive(model, "a", &sample(timestamp, path, data.into()));
}

fn log_to(model: &mut MemoryStore, timestamp: u64, path: &str, message: &str) {
    receive(model, "a", &record(timestamp, path, 2, message));
}

const MS: u64 = 1_000_000;

#[test]
fn a_new_store_has_the_default_limit() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_LIMIT, REQ_MEM_STEP
    // the wasm value is checked by the wasm build and the review only
    let expected: u64 = if cfg!(target_arch = "wasm32") {
        1 << 31
    } else {
        1 << 32
    };
    assert_eq!(MemoryStore::DEFAULT_MEMORY_LIMIT, expected);
    assert_eq!(MemoryStore::default().memory_limit(), expected);
}

#[test]
fn the_store_stays_within_its_limit() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_BLOCKS_FILL, REQ_MEM_CONSISTENT, REQ_MEM_LIMIT
    // verifies REQ_MEM_STEP
    // the bytes of new data of the mixed content: a drop takes at least a tenth of the limit
    let ticks: u64 = (0..1_000_000u64)
        .step_by(20)
        .map(|i| (size_of::<LogEntry>() + format!("tick {i}").len()) as u64)
        .sum();
    let mixed = 1_000_000 * (16 + 24) + 10_000 * 1600 + 100_000 * 12 + ticks;
    let max = u64::MAX;
    let step = |limit: u64| limit - limit / 10;
    // content, limit, what the heap is under after a drop, steps, the messages of step
    // i, the trims, the least share of the limit that the samples fill after a drop
    type Messages = fn(u64) -> Vec<proto::Message>;
    let rows: [(_, _, _, _, Messages, _, _); 5] = [
        (
            "mixed",
            4 << 20,
            step(4 << 20),
            1_000_000,
            |i| {
                let time = i * MS;
                let x = fields(&[("x", (i as f64).into())]);
                let mut messages = vec![sample(time, "f", i as f64), sample(time, "r", x)];
                if i % 100 == 0 {
                    let values = (0..100)
                        .map(|k| proto::Data::Int(if i + k == 0 { 1 << 60 } else { k as i64 }));
                    let times = proto::SampleTimes::Period {
                        timestamp: time,
                        period: MS,
                    };
                    messages.push(proto::Message::Samples(block("n", values.collect(), times)));
                }
                if i % 10 == 0 {
                    messages.push(sample(time, "s", format!("mode{}", i % 7).as_str()));
                }
                if i % 20 == 0 {
                    messages.push(record(time, "log/app", 2, &format!("tick {i}")));
                }
                messages
            },
            2..=mixed / ((4 << 20) / 10),
            0.0,
        ),
        (
            "ever new texts",
            1 << 18,
            1 << 18,
            200_000,
            |i| vec![sample(i * MS, "s", format!("id {i}").as_str())],
            1..=max,
            0.0,
        ),
        (
            "logs",
            1 << 20,
            step(1 << 20),
            100_000,
            |i| vec![record(i * MS, "log/app", 2, "a message of some length")],
            2..=max,
            0.0,
        ),
        // a log buffer that moves counts the old and the new one
        (
            "short logs",
            3 << 20,
            step(3 << 20),
            40_000,
            |i| vec![record(i * MS, "log/a", 2, "xxxxxxxxxx")],
            1..=max,
            0.0,
        ),
        (
            "floats",
            64 << 20,
            step(64 << 20),
            4_100_000,
            |i| {
                let mut messages = vec![sample(i * MS, "long", i as f64)];
                if i % 4 == 0 {
                    messages.push(sample(i * MS, &format!("short{}", i / 4 % 100), i as f64));
                }
                messages
            },
            3..=max,
            0.8,
        ),
    ];
    for (content, limit, under, steps, send, trims, fill) in rows {
        let mut model = MemoryStore::default();
        model.set_memory_limit(limit);
        let (mut trimmed, mut last) = (0, None);
        for i in 0..steps {
            for message in send(i) {
                receive(&mut model, "a", &message);
                let used = model.memory_used();
                assert!(used <= limit, "{content} {i}: {used}");
                if model.dropped_before() == last {
                    continue;
                }
                last = model.dropped_before();
                trimmed += 1;
                // with the blocks the next rows take, which a drop brings to the step
                let committed = model.committed();
                assert!(
                    used.max(committed) <= under,
                    "{content} {i}: {used} {committed}"
                );
                // a timestamp and a float per sample held, the fewest until the next drop
                let samples: usize = model.all_traces().map(|trace| trace.samples).sum();
                let filled = (16 * samples) as f64 / limit as f64;
                assert!(filled >= fill, "{content} {i}: {filled}");
            }
        }
        assert!(trims.contains(&trimmed), "{content}: {trimmed} trims");
        let mut texts = 0;
        for trace in model.traces.iter() {
            if let Samples::Strings(strings) = trace.samples {
                assert!(strings.held() <= trace.timestamps.len(), "{content}");
                texts += 1;
            }
        }
        let with_texts = matches!(content, "mixed" | "ever new texts");
        assert_eq!(texts > 0, with_texts, "{content}: {texts} traces of texts");
    }
}

#[test]
fn the_oldest_data_goes_by_time_from_every_trace_and_log() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_KEPT, REQ_MEM_WINDOW
    let mut model = MemoryStore::default();
    model.set_memory_limit(1 << 20);
    receive(
        &mut model,
        "a",
        &proto::Message::Hello(hello(1, None, Some(proto::Clock::Boot))),
    );
    let metadata = |path: &str, unit: &str| {
        proto::Message::TraceMetadata(proto::TraceMetadata {
            path: path.to_owned(),
            unit: unit.to_owned(),
            ..Default::default()
        })
    };
    receive(&mut model, "a", &metadata("slow", "V"));
    receive(&mut model, "a", &metadata("declared", "A"));
    receive(&mut model, "a", &announce("slow"));
    let mut sent: HashMap<&str, Vec<u64>> = HashMap::new();
    for i in 0..200_000u64 {
        let time = i * MS;
        let mut send = |model: &mut MemoryStore, path: &'static str, data: proto::Data| {
            put(model, time, path, data);
            sent.entry(path).or_default().push(time);
        };
        send(&mut model, "fast", (i as f64).into());
        if i % 1000 == 0 {
            send(&mut model, "slow", (i as f64).into());
        }
        if i % 10 == 0 {
            send(&mut model, "mode", format!("m{}", i % 5).as_str().into());
        }
        if i % 2 == 0 {
            send(
                &mut model,
                "imu",
                fields(&[("x", 1.0.into()), ("y", 2.0.into())]),
            );
        }
        if i < 100 {
            send(&mut model, "early", 1.0.into());
        }
        if i % 50 == 0 {
            log_to(&mut model, time, "log/app", "tick");
            sent.entry("log/app").or_default().push(time);
        }
    }
    let t = model.dropped_before().unwrap();
    let check = |kept: &[u64], sent: &[u64]| {
        let expected: Vec<u64> = sent.iter().copied().filter(|&time| time >= t).collect();
        assert_eq!(kept, expected);
    };
    for path in ["fast", "slow", "mode", "early"] {
        check(&model.traces.times_of(path), &sent[path]);
    }
    check(&model.traces.times_of("imu.x"), &sent["imu"]);
    let times: Vec<u64> = model
        .logs
        .get("log/app")
        .unwrap()
        .entries
        .iter()
        .map(|e| e.time)
        .collect();
    check(&times, &sent["log/app"]);
    assert!(model.traces.times_of("slow").len() < 200);
    assert_eq!(model.traces.times_of("early").len(), 0);
    assert_eq!(model.unit("slow"), Some("V"));
    assert!(model.all_traces().any(|trace| trace.path == "declared"));
    let set = model.actions.announced("a", "set").unwrap();
    assert_eq!(set.readback.as_deref(), Some("slow"));
    assert_eq!(model.time_base(), Some(TimeBase::SinceBoot));
    assert_eq!(readback_value(&model, "slow").as_deref(), Some("199000"));
    assert_eq!(model.readback_samples(Some("slow")), 200);
}

#[test]
fn ranges_count_the_kept_samples_only() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_CONSISTENT
    let mut model = MemoryStore::default();
    for i in 0..1000u64 {
        put(
            &mut model,
            i * MS,
            "a",
            if i < 300 { 1e6 } else { i as f64 },
        );
    }
    let (paths, samples) = (model.paths_version(), model.samples_version());
    model.drop_before(300 * MS);
    assert_eq!(model.trace("a").unwrap().range, Some((300.0, 999.0)));
    assert_ne!(model.samples_version(), samples);
    assert_eq!(model.paths_version(), paths);
    assert_eq!(model.origin(), Some(0));
}

#[test]
fn a_sample_older_than_the_window_is_dropped_silently() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_LATE
    let mut model = MemoryStore::default();
    model.set_memory_limit(1 << 18);
    let mut i = 0;
    while model.dropped_before().is_none() {
        put(&mut model, i * MS, "a", 1.0);
        i += 1;
    }
    for _ in 0..10 {
        put(&mut model, i * MS, "a", 1.0);
        i += 1;
    }
    let t = model.dropped_before().unwrap();
    model.take_notices();
    let (count, first, used) = {
        let a = model.traces.times_of("a");
        (a.len(), a[0], model.memory_used())
    };
    put(&mut model, t - 1, "a", 2.0);
    log_to(&mut model, t - 1, "log/a", "late");
    let a = model.traces.times_of("a");
    assert_eq!((a.len(), a[0]), (count, first));
    assert!(!model.logs.has_path("log/a"));
    assert_eq!(model.memory_used(), used);
    assert!(model.take_notices().is_empty());
    put(&mut model, i * MS, "a", 2.0);
    log_to(&mut model, i * MS, "log/a", "now");
    assert_eq!(model.traces.times_of("a").len(), count + 1);
    assert_eq!(model.logs.get("log/a").unwrap().entries.len(), 1);
}

#[test]
fn the_limit_is_set_read_and_lowered() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_API, REQ_MEM_REPORT
    let mut model = MemoryStore::default();
    for i in 0..100_000u64 {
        put(&mut model, i * MS, "a", i as f64);
    }
    assert_eq!(model.dropped_before(), None);
    assert!(model.memory_used() >= 1_600_000);
    model.set_memory_limit(1 << 19);
    assert_eq!(model.memory_limit(), 524_288);
    assert!(model.dropped_before().is_some());
    assert!(model.memory_used() <= 524_288);
    assert_eq!(model.traces.times_of("a").last(), Some(&(99_999 * MS)));
    assert_eq!(
        Store::memory(&model),
        Some(Memory {
            used: model.memory_used(),
            limit: 524_288,
            dropped_before: model.dropped_before(),
        })
    );
    model.clear();
    assert_eq!(model.memory_used(), 0);
    assert_eq!(model.dropped_before(), None);
    assert_eq!(model.memory_limit(), 524_288);
    put(&mut model, 1, "a", 1.0);
    Ingest::reset(&mut model);
    assert_eq!(model.memory_limit(), 524_288);
}

#[test]
fn a_late_text_after_a_trim_is_dropped() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_LATE
    let mut model = MemoryStore::default();
    model.set_memory_limit(1 << 20);
    put(&mut model, 50 * MS, "t", "first");
    for i in 0..6000u64 {
        log_to(&mut model, i * MS, "log/a", "a message of some length");
    }
    assert_eq!(model.dropped_before(), None);
    // the room for the text drops the data at its time
    put(&mut model, 100 * MS, "t", "x".repeat(300_000).as_str());
    assert!(model.dropped_before().is_some_and(|t| t > 100 * MS));
    assert_eq!(model.traces.times_of("t").len(), 0);
}

#[test]
fn a_copy_that_no_cut_lowers_keeps_a_window() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_LIMIT, REQ_MEM_STEP
    const LIMIT: u64 = 5 << 20;
    let mut model = MemoryStore::default();
    model.set_memory_limit(LIMIT);
    let n = 60_000u64;
    for i in 0..n {
        let record = proto::Data::Record(vec![
            ("x".to_owned(), 1.0.into()),
            ("y".to_owned(), proto::Data::Null),
        ]);
        put(&mut model, i * MS, "r", record);
    }
    // the column y gets its first value: a copy of all rows at once
    let record = fields(&[("x", 1.0.into()), ("y", 1.0.into())]);
    put(&mut model, n * MS, "r", record);
    assert!(model.memory_used() <= LIMIT, "{}", model.memory_used());
    let rows = model.traces.times_of("r.x").len();
    assert!(rows > 1000, "{rows}");
}

#[test]
fn a_column_grows_by_whole_blocks_and_frees_them_at_the_front() {
    // verifies REQ_LIB_STORE_DECLARED, REQ_MEM_BLOCKS_NOCOPY
    const LIMIT: u64 = 8 << 20;
    const N: usize = 2_000_000;
    let mut model = MemoryStore::default();
    model.set_memory_limit(LIMIT);
    crate::store::blocks::take_record();
    for i in 0..N as u64 {
        put(&mut model, i * MS, "a", i as f64);
        assert!(model.memory_used() <= LIMIT, "{i}");
    }
    let record = crate::store::blocks::take_record();
    // timestamps and values take a block per 512 rows, the summaries of groups of 256
    // rows a block per 128 groups
    assert_eq!(
        record.allocated,
        2 * N.div_ceil(512) + N.div_ceil(256 * 128)
    );
    assert_eq!(record.largest, 4096);
    assert!(model.dropped_before().is_some());
    let held = record.allocated - record.freed;
    assert!(held as u64 * 4096 <= LIMIT, "{held}");
}

#[test]
fn a_trace_is_described_by_its_kind_shape_and_range() {
    // verifies REQ_LIB_STORE, REQ_LIB_STORE_DECLARED, REQ_LIB_STORE_ONLY
    use crate::store::numbers::NumberKind::{Bool, Float, Integer};
    use proto::Data;
    let mut model = MemoryStore::default();
    let row = |a: Data, b: Data| Data::Array(vec![a, b]);
    for (timestamp, value) in [(1, -2.0), (2, 3.0)] {
        crate::store::testing::append(&mut model.traces, timestamp, "f", Data::Float(value));
        let first = row(Data::Float(value), Data::Float(0.5));
        let matrix = Data::Array(vec![first, row(Data::Float(1.0), Data::Null)]);
        crate::store::testing::append(&mut model.traces, timestamp, "m", matrix);
    }
    for (path, value) in [
        ("i", Data::Int(-7)),
        ("b", Data::Bool(true)),
        ("s", Data::from("on")),
        ("n", Data::Null),
        ("e", Data::Array(vec![Data::Null])),
    ] {
        crate::store::testing::append(&mut model.traces, 1, path, value);
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "d".to_owned(),
        unit: "V".to_owned(),
        ..Default::default()
    });
    use TraceKind::{Arrays, Declared, Nulls, Numbers, Strings};
    let m = Arrays {
        shape: &[2, 2],
        kind: Some(Float),
    };
    let e = Arrays {
        shape: &[1],
        kind: None,
    };
    let cases = [
        ("f", "f", Numbers(Float), 2, Some((-2.0, 3.0)), "float"),
        ("i", "i", Numbers(Integer), 1, Some((-7.0, -7.0)), "int"),
        ("b", "b", Numbers(Bool), 1, Some((1.0, 1.0)), "bool"),
        ("s", "s", Strings, 1, None, "string"),
        ("n", "n", Nulls, 1, None, "null"),
        ("d", "d", Declared, 0, None, "null"),
        ("m", "m", m, 2, Some((-2.0, 3.0)), "float[2×2]"),
        ("e", "e", e, 1, None, "null[1]"),
        // an element: the path of its array, its numbers and the range of its own
        ("m[0][1]", "m", Numbers(Float), 2, Some((0.5, 0.5)), "float"),
        ("m[1][1]", "m", Numbers(Float), 2, None, "float"),
        ("e[0]", "e", Numbers(Float), 1, None, "float"),
    ];
    for (asked, path, kind, samples, range, label) in cases {
        let trace = model.trace(asked).expect(asked);
        assert_eq!(
            (trace.path, trace.kind, trace.samples),
            (path, kind, samples),
            "{asked}"
        );
        assert_eq!(
            (trace.range, kind.label()),
            (range, label.to_owned()),
            "{asked}"
        );
    }
    for unknown in ["x", "m[2][0]", "m[0]", "f[0]"] {
        assert_eq!(model.trace(unknown), None, "{unknown}");
    }
    // the list holds the same descriptors, the elements not
    let listed: Vec<Trace<'_>> = model.all_traces().collect();
    let asked: Vec<Trace<'_>> = ["b", "d", "e", "f", "i", "m", "n", "s"]
        .map(|path| model.trace(path).unwrap())
        .into();
    assert_eq!(listed, asked);
}
