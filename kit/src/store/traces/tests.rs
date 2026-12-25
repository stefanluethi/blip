use super::*;
use crate::store::numbers::DisplayFormat;
use crate::store::query::engine::sample_of;
use crate::store::testing::{append, fields};
use crate::store::{Datum, Sample};
use proto::Data;

/// The sample at `row` of the trace at `path`, an array of `shape`, as text with at
/// most `max_len` elements per dimension.
fn written(traces: &Traces, path: &str, row: usize, shape: &[usize], max_len: usize) -> String {
    let value = sample_of(traces, path, row).value;
    value.format(shape, max_len, None, DisplayFormat::Default, None)
}

fn array(elements: &[f64]) -> Data {
    Data::Array(elements.iter().copied().map(Data::Float).collect())
}

fn traces(samples: &[(&str, Data)]) -> Traces {
    let mut traces = Traces::default();
    for (timestamp, (path, value)) in samples.iter().enumerate() {
        traces.append(&proto::Sample {
            timestamp: timestamp as u64,
            path: path.to_string(),
            value: value.clone(),
        });
    }
    traces
}

fn values(traces: &Traces, path: &str) -> Vec<f64> {
    let numbers = traces.numbers_of(path).unwrap();
    numbers.into_iter().map(Number::as_f64).collect()
}

/// Compares the bit patterns, so NaN equals NaN.
fn assert_values(actual: Vec<f64>, expected: &[f64]) {
    // any NaN, also the one of a null
    let bits = |values: &[f64]| {
        values
            .iter()
            .map(|value| {
                if value.is_nan() {
                    u64::MAX
                } else {
                    value.to_bits()
                }
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(&actual), bits(expected));
}

#[test]
fn series_know_the_range_of_all_their_values() {
    let traces = traces(&[
        ("a", Data::Null),
        ("a", Data::Float(2.0)),
        ("a", Data::Float(-1.0)),
        ("a", Data::Float(f64::NAN)),
        ("a", Data::Int(5)),
        ("v", array(&[1.0, 10.0])),
        ("v", array(&[-3.0, 20.0])),
        ("n", Data::Null),
    ]);
    let range = |path| traces.describe(path).unwrap().range;
    assert_eq!(range("a"), Some((-1.0, 5.0)));
    assert_eq!(range("v[0]"), Some((-3.0, 1.0)));
    assert_eq!(range("v[1]"), Some((10.0, 20.0)));
    assert_eq!(range("n"), None);
    assert_eq!(traces.get("v").unwrap().value_range(), Some((-3.0, 20.0)));
    assert_eq!(traces.get("n").unwrap().value_range(), None);
}

#[test]
fn records_split_into_field_traces() {
    // verifies REQ_PROTO_RECORD_FIELDS
    let imu = fields(&[
        ("x", Data::Float(0.5)),
        ("acc", fields(&[("z", Data::Uint(9))])),
    ]);
    let traces = traces(&[("imu", imu)]);
    let paths: Vec<&str> = traces.iter().map(|trace| trace.path).collect();
    assert_eq!(paths, ["imu.acc.z", "imu.x"]);
    assert_values(values(&traces, "imu.x"), &[0.5]);
    assert_eq!(
        traces.describe("imu.acc.z").unwrap().kind,
        TraceKind::Numbers(NumberKind::Integer)
    );
}

#[test]
fn fields_start_marks_where_record_fields_begin() {
    let imu = fields(&[("acc", fields(&[("z", Data::Uint(9))]))]);
    let traces = traces(&[("sensors/imu", imu), ("v1.2", Data::Float(1.0))]);
    let fields_start = |path| traces.get(path).unwrap().fields_start;
    assert_eq!(fields_start("sensors/imu.acc.z"), Some(11));
    // a dot in a path that is not a record is part of the name
    assert_eq!(fields_start("v1.2"), None);
}

#[test]
fn late_samples_are_put_in_the_order_of_their_timestamps() {
    let mut traces = Traces::default();
    let mut push = |timestamp, path: &str, data: Data| {
        traces.append(&proto::Sample {
            timestamp,
            path: path.to_owned(),
            value: data,
        });
    };
    for (timestamp, value) in [(10, 1.0), (30, 3.0), (20, 2.0), (5, 0.5), (30, 4.0)] {
        push(timestamp, "n", Data::Float(value));
        push(timestamp, "s", Data::String(value.to_string()));
        push(timestamp, "a", array(&[value, -value]));
    }
    push(25, "n", Data::Null);

    let n = traces.get("n").unwrap();
    assert_eq!(traces.times_of("n"), [5, 10, 20, 25, 30, 30]);
    assert_values(values(&traces, "n"), &[0.5, 1.0, 2.0, f64::NAN, 3.0, 4.0]);
    let Samples::Numbers(numbers) = &n.samples else {
        panic!("numbers expected");
    };
    assert!(numbers.is_null(3) && !numbers.is_null(4));
    let texts: Vec<String> = (0..5)
        .map(|index| written(&traces, "s", index, &[], 4))
        .collect();
    assert_eq!(texts, ["0.5", "1", "2", "3", "4"]);
    let second = traces.numbers_of("a[1]").unwrap();
    assert_eq!(second, [-0.5, -1.0, -2.0, -3.0, -4.0].map(Number::Float));
}

#[test]
fn records_keep_the_fields_of_their_first() {
    // verifies REQ_PROTO_RECORD_FIELDS
    let mut traces = traces(&[
        ("a", fields(&[("b", fields(&[("c", Data::Uint(1))]))])),
        (
            "x",
            fields(&[("y", Data::Float(1.0)), ("s", Data::from("on"))]),
        ),
    ]);
    fn append(traces: &mut Traces, timestamp: u64, path: &str, value: Data) {
        traces.append(&proto::Sample {
            timestamp,
            path: path.to_owned(),
            value,
        });
    }
    // the field of a record has the path `a.b.c`
    append(&mut traces, 10, "a.b", fields(&[("c", Data::Uint(2))]));
    // a string does not fit the float field, which is null
    let text = fields(&[("y", Data::from("text")), ("s", Data::from("off"))]);
    append(&mut traces, 11, "x", text);
    // other fields than those of the first record
    append(&mut traces, 12, "x", fields(&[("y", Data::Float(3.0))]));
    let more = fields(&[
        ("y", Data::Float(4.0)),
        ("s", Data::from("on")),
        ("z", Data::Uint(1)),
    ]);
    append(&mut traces, 13, "x", more);
    // a missing record leaves a gap
    append(&mut traces, 14, "x", Data::Null);

    assert!(traces.get("a.b").is_none());
    assert_eq!(traces.times_of("a.b.c"), [0]);
    assert_eq!(traces.tables().count(), 2);
    assert_eq!(traces.times_of("x.y"), [1, 11, 14]);
    assert_values(values(&traces, "x.y"), &[1.0, f64::NAN, f64::NAN]);
    assert!(traces.get("x.z").is_none());
    assert!(traces.warned("x.y"));
}

#[test]
fn values_far_older_than_the_newest_are_dropped() {
    let mut traces = Traces::default();
    let mut append = |timestamp: u64| {
        traces.append(&proto::Sample {
            timestamp,
            path: "a".to_owned(),
            value: Data::Float(timestamp as f64),
        });
    };
    for timestamp in 1..=MAX_LATE as u64 + 10 {
        append(timestamp * 10);
    }
    // late, but not too late
    let newest = (MAX_LATE as u64 + 10) * 10;
    append(newest - 5);
    // too late
    append(5);
    let a = traces.get("a").unwrap();
    assert_eq!(a.timestamps.len(), MAX_LATE + 11);
    assert_eq!(a.timestamps[0], 10);
    assert_eq!(a.timestamps[MAX_LATE + 9], newest - 5);
    assert!(traces.times_of("a").is_sorted());
    assert!(traces.warned("a"));
}

#[test]
fn kinds_change_when_a_trace_turns_out_of_another_kind() {
    let mut traces = Traces::default();
    let mut append = |value: Data| {
        traces.append(&proto::Sample {
            timestamp: 0,
            path: "a".to_owned(),
            value,
        });
        traces.kinds()
    };
    let nulls = append(Data::Null);
    let ints = append(Data::Uint(1));
    assert_ne!(ints, nulls);
    assert_eq!(append(Data::Uint(2)), ints);
    assert_ne!(append(Data::Float(0.5)), ints);
}

#[test]
fn integer_traces_switch_to_float() {
    // verifies REQ_PROTO_TRACE_TYPE
    let traces = traces(&[
        ("a", Data::Uint(0)),
        ("a", Data::Int(-1)),
        ("a", Data::Float(0.5)),
    ]);
    let kind = traces.describe("a").unwrap().kind;
    assert_eq!(kind, TraceKind::Numbers(NumberKind::Float));
    assert_values(values(&traces, "a"), &[0.0, -1.0, 0.5]);
}

#[test]
fn samples_of_another_kind_are_dropped() {
    // verifies REQ_PROTO_TRACE_TYPE
    let traces = traces(&[
        ("a", Data::Float(1.0)),
        ("a", Data::from("text")),
        ("a", Data::Bool(true)),
        ("a", Data::Float(2.0)),
    ]);
    assert_values(values(&traces, "a"), &[1.0, 2.0]);
    assert_eq!(traces.times_of("a"), [0, 3]);
    assert!(traces.warned("a"));
}

#[test]
fn a_scalar_trace_does_not_turn_into_a_record() {
    // verifies REQ_PROTO_TRACE_TYPE
    let traces = traces(&[
        ("a", Data::Float(1.0)),
        ("a", fields(&[("x", Data::Float(2.0))])),
    ]);
    assert!(traces.get("a.x").is_none());
    assert!(traces.warned("a"));
}

#[test]
fn null_is_a_gap() {
    let bools = traces(&[
        ("a", Data::Null),
        ("a", Data::Bool(true)),
        ("a", Data::Null),
    ]);
    assert_eq!(
        bools.describe("a").unwrap().kind,
        TraceKind::Numbers(NumberKind::Bool)
    );
    assert_values(values(&bools, "a"), &[f64::NAN, 1.0, f64::NAN]);

    let strings = traces(&[("s", Data::Null), ("s", Data::from("on"))]);
    let trace = strings.get("s").unwrap();
    let Samples::Strings(texts) = trace.samples else {
        panic!("strings expected");
    };
    assert_eq!((texts.get(0), texts.get(1)), (None, Some("on")));
}

#[test]
fn a_null_record_is_a_gap_in_all_fields() {
    // verifies REQ_PROTO_RECORD_FIELDS
    let imu = fields(&[("x", Data::Float(1.0)), ("y", Data::Float(2.0))]);
    let traces = traces(&[("imu", Data::Null), ("imu", imu), ("imu", Data::Null)]);
    // the trace the leading null created turned into the record
    assert!(traces.get("imu").is_none());
    assert_values(values(&traces, "imu.x"), &[f64::NAN, 1.0, f64::NAN]);
    assert_values(values(&traces, "imu.y"), &[f64::NAN, 2.0, f64::NAN]);
}

#[test]
fn a_null_is_no_gap_in_traces_with_a_dot_in_their_names() {
    let imu = fields(&[("x", Data::Float(1.0))]);
    let traces = traces(&[
        ("v1.2", Data::Float(1.0)),
        ("imu", imu),
        ("v1", Data::Null),
        ("imu.x", Data::Null),
    ]);
    assert_values(values(&traces, "v1.2"), &[1.0]);
    assert_eq!(*traces.get("v1").unwrap().samples, Samples::Empty(1));
    // `imu.x` is a field of the record, values cannot be sent to it
    assert_values(values(&traces, "imu.x"), &[1.0]);
}

#[test]
fn arrays_keep_their_shape() {
    // verifies REQ_PROTO_TRACE_TYPE
    let matrix = |a: f64| Data::Array(vec![array(&[a, 1.0, 2.0]), array(&[3.0, 4.0, 5.0])]);
    let traces = traces(&[
        ("m", Data::Null),
        ("m", matrix(0.0)),
        ("m", Data::Array(vec![array(&[0.0])])),
        ("m", Data::Array(vec![array(&[0.0, 1.0, 2.0]), Data::Null])),
        ("m", matrix(10.0)),
    ]);
    let trace = traces.get("m").unwrap();
    assert_eq!(trace.descriptor().kind.label(), "float[2×3]");
    assert_eq!(traces.times_of("m"), [0, 1, 3, 4]);
    assert_values(values(&traces, "m[0][0]"), &[f64::NAN, 0.0, 0.0, 10.0]);
    assert_values(values(&traces, "m[1][2]"), &[f64::NAN, 5.0, f64::NAN, 5.0]);
    assert!(traces.numbers_of("m[2][0]").is_none());
    assert!(traces.numbers_of("m[0]").is_none());
    assert!(traces.numbers_of("m").is_none());
}

#[test]
fn arrays_without_elements_are_kept() {
    let empty = || Data::Array(vec![]);
    let traces = traces(&[
        ("e", Data::Null),
        ("e", empty()),
        ("e", empty()),
        ("m", Data::Array(vec![empty(), empty()])),
    ]);
    let e = traces.get("e").unwrap();
    assert_eq!(e.timestamps.len(), 3);
    assert_eq!(e.descriptor().kind.label(), "null[0]");
    assert_eq!(written(&traces, "e", 1, &[0], 8), "[]");
    assert_eq!(e.value_range(), None);
    let m = traces.get("m").unwrap();
    assert_eq!(m.descriptor().kind.label(), "null[2×0]");
    assert!(traces.numbers_of("e[0]").is_none());

    // also when a sample arrives late
    let mut traces = traces;
    traces.append(&proto::Sample {
        timestamp: 0,
        path: "m".to_owned(),
        value: Data::Array(vec![empty(), empty()]),
    });
    assert_eq!(traces.times_of("m"), [0, 3]);
}

#[test]
fn arrays_hold_numbers_or_bools_only() {
    // verifies REQ_PROTO_TRACE_TYPE
    let traces = traces(&[
        ("a", Data::Array(vec![Data::Uint(1), Data::Null])),
        ("a", Data::Array(vec![Data::Float(0.5), Data::Uint(2)])),
        ("a", Data::Array(vec![Data::Bool(true), Data::Uint(2)])),
        ("a", Data::Array(vec![Data::from("x"), Data::Uint(2)])),
    ]);
    assert_eq!(
        traces.get("a").unwrap().descriptor().kind.label(),
        "float[2]"
    );
    assert_values(values(&traces, "a[1]"), &[f64::NAN, 2.0]);
}

#[test]
fn an_array_that_is_dropped_does_not_set_the_shape() {
    // verifies REQ_PROTO_TRACE_TYPE
    let traces = traces(&[
        ("a", Data::Null),
        ("a", Data::Array(vec![Data::Bool(true), Data::Uint(1)])),
        ("a", array(&[1.0, 2.0, 3.0])),
    ]);
    let kind = traces.get("a").unwrap().descriptor().kind.label();
    assert_eq!(kind, "float[3]");
    assert_values(values(&traces, "a[1]"), &[f64::NAN, 2.0]);
}

#[test]
fn elements_are_found_at_a_path_with_brackets_of_its_own() {
    // verifies REQ_PROTO_METADATA
    let record = Data::Record(vec![("phase".to_owned(), array(&[3.0, 4.0]))]);
    let mut traces = traces(&[
        ("m", array(&[9.0])),
        ("m[0]", array(&[1.0, 2.0])),
        ("m[1]", record),
        ("temp [C]", array(&[5.0, 6.0])),
    ]);
    for path in ["m[0]", "m[1].phase", "temp [C]"] {
        traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            unit: path.into(),
            ..Default::default()
        });
    }
    for (array, value) in [("m[0]", 2.0), ("m[1].phase", 4.0), ("temp [C]", 6.0)] {
        let element = element_path(array, &[1]);
        assert_eq!(
            traces.numbers_of(&element),
            Some(vec![Number::Float(value)]),
            "{element}"
        );
        assert_eq!(traces.unit(&element), Some(array));
    }
}

#[test]
fn element_paths_round_trip() {
    assert_eq!(element_path("a/b", &[1, 20]), "a/b[1][20]");
    let parsed = |path| parse_element_path(path).collect::<Vec<_>>();
    // a trace may have an index in its own path
    assert_eq!(
        parsed("a/b[1][20]"),
        [("a/b[1]", vec![20]), ("a/b", vec![1, 20])]
    );
    for path in ["a[1]/b", "a[x]", "a"] {
        assert_eq!(parsed(path), [], "{path}");
    }
}

#[test]
fn the_elements_of_an_array_sample_are_in_row_major_order() {
    let matrix = Data::Array(vec![array(&[0.5, 1.0, 2.0]), array(&[3.0, 4.0, 5.0])]);
    let traces = traces(&[("m", matrix)]);
    let elements = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0].map(Number::Float);
    let Sample { value, .. } = sample_of(&traces, "m", 0);
    assert_eq!(value, Datum::Array(elements.into()));
}

#[test]
fn integers_are_exact() {
    let big = Data::Uint((1 << 53) + 1);
    let traces = traces(&[("a", big.clone()), ("m", Data::Array(vec![big]))]);
    assert_eq!(written(&traces, "a", 0, &[], 8), "9007199254740993");
    assert_eq!(written(&traces, "m", 0, &[1], 8), "[9007199254740993]");
    let numbers = traces.numbers_of("m[0]").unwrap();
    assert_eq!(numbers[0], Number::Int((1 << 53) + 1));
}

#[test]
fn elements_have_the_unit_of_their_array() {
    let mut traces = Traces::default();
    traces.set_metadata(&proto::TraceMetadata {
        path: "imu.acc".into(),
        unit: "m/s²".into(),
        ..Default::default()
    });
    traces.set_metadata(&proto::TraceMetadata {
        path: "speed".into(),
        unit: "".into(),
        ..Default::default()
    });
    assert_eq!(traces.unit("imu.acc"), Some("m/s²"));
    assert_eq!(traces.unit("imu.acc[2]"), Some("m/s²"));
    assert_eq!(traces.unit("imu.gyro"), None);
    assert_eq!(traces.unit("speed"), None);
}

#[test]
fn metadata_applies_to_fields_and_elements() {
    // verifies REQ_PROTO_METADATA
    use proto::{ExpectedRange, TraceMetadata};

    let with_range = |path: &str, min, max| TraceMetadata {
        path: path.into(),
        unit: "m/s²".into(),
        description: "Acceleration".into(),
        range: Some(ExpectedRange { min, max }),
        ..Default::default()
    };
    let mut traces = Traces::default();
    traces.set_metadata(&with_range("imu.acc", -20.0, 20.0));
    traces.set_metadata(&TraceMetadata {
        path: "motor/mode".into(),
        labels: [(0, "Idle".to_owned()), (1, "Run".to_owned())].into(),
        ..Default::default()
    });
    assert_eq!(traces.description("imu.acc[0]"), Some("Acceleration"));
    assert_eq!(traces.expected("imu.acc[2]"), Some((-20.0, 20.0)));
    assert_eq!(traces.unit("imu.acc"), Some("m/s²"));
    assert_eq!(
        traces.labels("motor/mode").map(|labels| labels.len()),
        Some(2)
    );
    assert!(traces.labels("imu").is_none());
    // a range that is not usable is dropped, the rest kept
    for (min, max) in [(5.0, 5.0), (f64::NAN, 1.0)] {
        traces.set_metadata(&with_range("imu.acc", min, max));
        assert_eq!(traces.expected("imu.acc"), None);
        assert_eq!(traces.unit("imu.acc"), Some("m/s²"));
    }
    traces.clear_samples();
    assert_eq!(traces.unit("imu.acc"), Some("m/s²"));
    // metadata with only a path removes the entry
    traces.set_metadata(&TraceMetadata {
        path: "imu.acc".into(),
        ..Default::default()
    });
    assert!(traces.metadata("imu.acc").is_none());
}

#[test]
fn only_the_metadata_of_a_plain_trace_declares_it_before_data() {
    // verifies REQ_LIB_STORE_DECLARED
    let mut traces = Traces::default();
    for path in ["imu", "imu.t", "imu.acc[0]", "v"] {
        traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            description: format!("About {path}"),
            ..Default::default()
        });
    }
    let paths = |traces: &Traces| -> Vec<String> {
        traces.iter().map(|trace| trace.path.to_owned()).collect()
    };
    // a record is known by the metadata of its fields, an element is no trace
    assert_eq!(paths(&traces), ["imu.t", "v"]);
    let pos = fields(&[("x", Data::Float(1.0))]);
    let imu = fields(&[
        ("t", Data::Float(1.0)),
        ("acc", array(&[1.0, 2.0])),
        ("pos", pos),
    ]);
    crate::store::testing::append(&mut traces, 0, "imu", imu);
    traces.set_metadata(&proto::TraceMetadata {
        path: "imu.pos".into(),
        unit: "m".into(),
        ..Default::default()
    });
    // once data arrived, the metadata applies, and a nested record is no trace either
    assert_eq!(paths(&traces), ["imu.acc", "imu.pos.x", "imu.t", "v"]);
    assert_eq!(traces.description("imu"), Some("About imu"));
    assert_eq!(traces.description("imu.acc[0]"), Some("About imu.acc[0]"));
}

#[test]
fn a_dropped_text_is_freed_and_its_id_reused() {
    let mut strings = Strings::default();
    for text in ["a", "b", "a"] {
        strings.push(Some(text));
    }
    strings.drop_front(2);
    assert_eq!((strings.held(), strings.text_bytes()), (1, 98));
    strings.push(Some("c"));
    assert_eq!((strings.get(0), strings.get(1)), (Some("a"), Some("c")));
    assert_eq!((strings.held(), strings.text_bytes()), (2, 196));
}

#[test]
fn an_element_has_the_metadata_of_the_trace_it_is_of() {
    // verifies REQ_PROTO_METADATA
    let row = |a: f64| Data::Array(vec![Data::Float(a), Data::Float(a + 1.0)]);
    let mut traces = Traces::default();
    append(&mut traces, 1, "a", Data::Array(vec![row(1.0), row(3.0)]));
    append(&mut traces, 1, "a[0]", Data::Float(9.0));
    for (path, unit) in [("a", "V"), ("a[0]", "rpm"), ("b", "A")] {
        traces.set_metadata(&proto::TraceMetadata {
            path: path.to_owned(),
            unit: unit.to_owned(),
            ..Default::default()
        });
    }
    // the last one before its first sample
    for (path, unit) in [("a[0]", "rpm"), ("a[0][1]", "V"), ("b[1]", "A")] {
        assert_eq!(traces.unit(path), Some(unit), "{path}");
    }
}

#[test]
fn drop_before_cuts_every_table_at_one_time() {
    let mut traces = Traces::default();
    for t in 0..10u64 {
        let record = fields(&[
            ("a", Data::Int(t as i64)),
            ("s", Data::String(format!("t{}", t % 3))),
        ]);
        for (path, value) in [("x", Data::Float(t as f64)), ("r", record)] {
            let path = path.to_string();
            traces.append(&proto::Sample {
                timestamp: t,
                path,
                value,
            });
        }
    }
    traces.drop_before(5);
    fn times(traces: &Traces, path: &str) -> Vec<u64> {
        traces.times_of(path)
    }
    assert_eq!(times(&traces, "x"), [5, 6, 7, 8, 9]);
    assert_eq!(times(&traces, "r.a"), [5, 6, 7, 8, 9]);
    assert_eq!(traces.describe("x").unwrap().range, Some((5.0, 9.0)));
    assert_eq!(written(&traces, "r.s", 0, &[], 1), "t2");
    assert_eq!(
        (traces.time_span(), traces.text_bytes()),
        (Some((5, 9)), 300)
    );

    traces.drop_before(10);
    assert_eq!(times(&traces, "x"), [0u64; 0]);
    assert_eq!((traces.time_span(), traces.text_bytes()), (None, 0));
}

#[test]
fn a_full_table_takes_no_row_until_recounted() {
    let insert = |traces: &mut Traces, t: u64| {
        let tape = crate::store::value::Value::from(&Data::Float(0.0));
        let mut flat = Flat::default();
        flat.fill(tape.as_ref());
        traces.insert("x", t, &flat, tape.texts())
    };
    let mut traces = Traces::default();
    assert_eq!(insert(&mut traces, 0), Inserted::Done);
    assert_eq!(insert(&mut traces, 1), Inserted::Full);
    assert_eq!(traces.times_of("x").len(), 1);
    // the rest of the first block of timestamps and values
    assert_eq!(traces.recount().rows, 511);
    assert_eq!(insert(&mut traces, 1), Inserted::Done);
    assert_eq!(traces.times_of("x").len(), 2);
}
