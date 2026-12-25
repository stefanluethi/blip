use crate::proto::Data;
use crate::store::numbers::Number;
use crate::store::testing::append;
use crate::store::{Datum, Every, M4, MemoryStore, Pick, Rows, Run, Sample, Store};

/// The samples of a trace as the test keeps them: time and a value per lane, `None`
/// for null.
pub(crate) type Model = Vec<(u64, Vec<Option<f64>>)>;

/// A float trace `a` with a spike, nulls, an infinite value, an empty stretch of time
/// and a late sample, an array trace `v` of two elements with nulls, and a staircase
/// `w` of a slow sine, all with the samples before 300 ns dropped, so that the first
/// block is a part one.
pub(crate) fn traces() -> (MemoryStore, Model, Model, Model) {
    let mut store = MemoryStore::default();
    let mut a: Model = (0..3000u64)
        .map(|k| {
            let time = if k < 1500 { 10 * k } else { 10 * k + 20_000 };
            let value = match k {
                700 => Some(1e6),
                1000..1010 => None,
                1200 => Some(f64::INFINITY),
                _ => Some(((k * 37) % 101) as f64 - 50.0),
            };
            (time, vec![value])
        })
        .collect();
    let mut v: Model = (0..600u64)
        .map(|k| {
            let second = (k % 97 != 5).then_some(-((k % 11) as f64));
            (50 * k, vec![Some(((k * 13) % 29) as f64), second])
        })
        .collect();
    // plateaus that fill whole groups, steps inside groups, nulls and an infinite value
    // in a plateau; denser at first, so that the drop takes a whole group
    let mut w: Model = (0..10_000u64)
        .map(|k| {
            let time = if k < 600 { k } else { 600 + 4 * (k - 600) };
            let level = (3.5 * (k as f64 * std::f64::consts::TAU / 8000.0).sin()).floor();
            let value = match k {
                6000..6003 => None,
                6100 => Some(f64::INFINITY),
                _ => Some(20.0 * level + 5.0),
            };
            (time, vec![value])
        })
        .collect();
    let data = |value: Option<f64>| value.map_or(Data::Null, Data::Float);
    for (time, values) in &w {
        append(&mut store.traces, *time, "w", data(values[0]));
    }
    for (time, values) in &a {
        append(&mut store.traces, *time, "a", data(values[0]));
    }
    for (time, values) in &v {
        let elements = values.iter().copied().map(data).collect();
        append(&mut store.traces, *time, "v", Data::Array(elements));
    }
    // late samples: the lowest value in the middle of a block, and one at the first row
    // of a group, which shortens the time the last row of the group before holds
    for (time, value) in [(4005, -999.0), (5105, 77.0)] {
        append(&mut store.traces, time, "a", Data::Float(value));
        let at = a.partition_point(|(t, _)| *t <= time);
        a.insert(at, (time, vec![Some(value)]));
    }
    // the lowest value late as the last row of a group in a plateau, so that the next
    // group rises from it at its first row
    append(&mut store.traces, 8433, "w", Data::Float(-75.0));
    let at = w.partition_point(|(t, _)| *t <= 8433);
    w.insert(at, (8433, vec![Some(-75.0)]));
    store.traces.drop_before(300);
    for model in [&mut a, &mut v, &mut w] {
        model.retain(|(time, _)| *time >= 300);
    }
    (store, a, v, w)
}

/// The buckets of `model` from `starts` to `stop` by a plain pass over its samples.
fn plain(model: &Model, starts: &[u64], stop: u64) -> M4 {
    let lanes = model[0].1.len();
    let mut m4 = M4 {
        starts: starts.to_vec(),
        lanes,
        ..M4::default()
    };
    for (i, &start) in starts.iter().enumerate() {
        let inside = |&&(time, _): &&(u64, Vec<Option<f64>>)| match starts.get(i + 1) {
            Some(&next) => (start..next).contains(&time),
            None => (start..=stop).contains(&time),
        };
        let samples: Vec<_> = model.iter().filter(inside).collect();
        for lane in 0..lanes {
            let finite: Vec<(u64, f64)> = (samples.iter())
                .filter_map(|(time, values)| Some((*time, values[lane]?)))
                .filter(|(_, value)| value.is_finite())
                .collect();
            let extreme = |better: fn(f64, f64) -> bool| {
                let first = finite.first().copied();
                finite
                    .iter()
                    .fold(first, |best, &(time, value)| match best {
                        Some((_, low)) if !better(value, low) => best,
                        _ => Some((time, value)),
                    })
            };
            let select = |sample: Option<(u64, f64)>| sample.map(|(t, v)| (t, Number::Float(v)));
            m4.first.push(select(finite.first().copied()));
            m4.min.push(select(extreme(|value, low| value < low)));
            m4.max.push(select(extreme(|value, high| value > high)));
            m4.last.push(select(finite.last().copied()));
            m4.count.push(finite.len() as u64);
            m4.gaps.push((samples.len() - finite.len()) as u64);
        }
    }
    m4
}

#[test]
fn buckets_hold_what_a_plain_pass_over_the_samples_gives() {
    // verifies REQ_LIB_QUERY_BUCKETS, REQ_LIB_QUERY_SELECTORS, REQ_MEM_BLOCKS_SUMMARIES
    let (store, a, v, w) = traces();
    let v1 = lane(&v, 1);
    let cases: [(Every, (u64, u64), &[u64]); 8] = [
        (Every::All, (0, u64::MAX), &[0]),
        // whole groups of 256 rows, the last ending with the range, and parts of groups
        (Every::All, (2560, 10_219), &[2560]),
        (Every::Count(2), (1234, 14_321), &[1234, 7778]),
        (
            Every::Count(5),
            (0, 49_999),
            &[0, 10_000, 20_000, 30_000, 40_000],
        ),
        (
            Every::Step {
                step: 4000,
                offset: 1500,
            },
            (200, 50_000),
            &[
                200, 1500, 5500, 9500, 13_500, 17_500, 21_500, 25_500, 29_500, 33_500, 37_500,
                41_500, 45_500, 49_500,
            ],
        ),
        (Every::Count(3), (4000, 4010), &[4000, 4003, 4007]),
        (
            Every::Step { step: 7, offset: 0 },
            (4000, 4010),
            &[4000, 4004],
        ),
        // no sample of `a` in the range
        (Every::All, (15_000, 34_000), &[15_000]),
    ];
    for (every, range, starts) in cases {
        for (path, model) in [("a", &a), ("v", &v), ("v[1]", &v1), ("w", &w)] {
            let expected = plain(model, starts, range.1);
            let m4 = store.m4(path, range, every);
            assert_eq!(m4, Some(expected), "{path} {every:?} {range:?}");
        }
    }
    // the spike, with its own time
    let all = store.m4("a", (0, u64::MAX), Every::All).unwrap();
    assert_eq!(all.max, [Some((7000, Number::Float(1e6)))]);
    assert_eq!(all.gaps, [11]);
}

#[test]
fn a_scan_hands_the_numbers_of_a_range_in_order() {
    // verifies REQ_LIB_QUERY_SCAN
    let (mut store, a, v, w) = traces();
    for time in [1, 2] {
        append(&mut store.traces, time, "s", Data::from("on"));
        append(&mut store.traces, time, "n", Data::Null);
    }
    let (v0, v1) = (lane(&v, 0), lane(&v, 1));
    for range in [
        (0, u64::MAX),
        (2560, 10_219),
        (4000, 4010),
        (15_000, 34_000),
    ] {
        for (path, model) in [("a", &a), ("v[0]", &v0), ("v[1]", &v1), ("w", &w)] {
            let mut scanned = Vec::new();
            let held = store.scan(path, range, &mut |times, values| {
                assert_eq!(times.len(), values.len());
                scanned.extend(times.iter().copied().zip(values.iter().copied()));
            });
            let expected: Vec<(u64, f64)> = (model.iter())
                .filter(|(time, _)| (range.0..=range.1).contains(time))
                .map(|(time, values)| (*time, values[0].unwrap_or(f64::NAN)))
                .collect();
            assert!(held, "{path}");
            // compared as text, as NaN is not equal to itself
            assert_eq!(
                format!("{scanned:?}"),
                format!("{expected:?}"),
                "{path} {range:?}"
            );
        }
    }
    // a whole array, texts, nulls and a path not held
    for path in ["v", "s", "n", "x"] {
        let mut visit = |_: &[u64], _: &[f64]| panic!("{path} has no numbers");
        assert!(!store.scan(path, (0, u64::MAX), &mut visit), "{path}");
    }
}

/// The samples of `lane` of the array `model`.
pub(crate) fn lane(model: &Model, lane: usize) -> Model {
    (model.iter())
        .map(|(time, values)| (*time, vec![values[lane]]))
        .collect()
}

#[test]
fn buckets_of_texts_count_them_and_no_range_or_step_has_no_answer() {
    // verifies REQ_LIB_QUERY_BUCKETS, REQ_LIB_QUERY_SELECTORS
    let mut store = MemoryStore::default();
    for (time, text) in [(10, Some("on")), (20, None), (30, Some("off"))] {
        let value = text.map_or(Data::Null, |text| Data::String(text.into()));
        append(&mut store.traces, time, "s", value);
    }
    let texts = store.m4("s", (0, 100), Every::All).unwrap();
    assert_eq!(
        (texts.count, texts.gaps, texts.min),
        (vec![2], vec![1], vec![None])
    );
    let m4 = |every, range| store.m4("s", range, every);
    assert_eq!(m4(Every::Step { step: 0, offset: 0 }, (0, 100)), None);
    assert_eq!(m4(Every::All, (100, 0)), None);
    assert!(m4(Every::Count(0), (0, 100)).unwrap().starts.is_empty());
}

#[test]
fn the_sample_at_a_time_is_picked_as_it_is() {
    // verifies REQ_LIB_QUERY_AT
    let mut store = MemoryStore::default();
    let number = |value: Option<f64>| value.map_or(Data::Null, Data::Float);
    let array = |values: [Option<f64>; 2]| Data::Array(values.map(number).to_vec());
    let samples: [(&str, [Data; 2]); 4] = [
        ("n", [Data::Float(1.5), Data::Null]),
        ("s", [Data::String("on".into()), Data::Null]),
        ("b", [Data::Bool(true), Data::Bool(false)]),
        (
            "v",
            [array([Some(1.0), Some(2.0)]), array([None, Some(4.0)])],
        ),
    ];
    for (path, values) in samples {
        for (time, value) in [10, 20].into_iter().zip(values) {
            append(&mut store.traces, time, path, value);
        }
    }
    let float = |value| Datum::Number(Number::Float(value));
    let null = Datum::Number(Number::Null);
    let values: [(&str, [Datum; 2]); 5] = [
        ("n", [float(1.5), null.clone()]),
        ("s", [Datum::Text("on".into()), null.clone()]),
        (
            "b",
            [
                Datum::Number(Number::Bool(true)),
                Datum::Number(Number::Bool(false)),
            ],
        ),
        (
            "v",
            [
                Datum::Array([Number::Float(1.0), Number::Float(2.0)].into()),
                Datum::Array([Number::Null, Number::Float(4.0)].into()),
            ],
        ),
        ("v[1]", [float(2.0), float(4.0)]),
    ];
    use Pick::{AtOrAfter, AtOrBefore, Nearest};
    let cases = [
        (5, AtOrBefore, None),
        (5, AtOrAfter, Some(10)),
        (5, Nearest, Some(10)),
        (10, AtOrBefore, Some(10)),
        (10, AtOrAfter, Some(10)),
        (14, AtOrBefore, Some(10)),
        (14, AtOrAfter, Some(20)),
        (15, Nearest, Some(10)),
        (16, Nearest, Some(20)),
        (25, AtOrBefore, Some(20)),
        (25, AtOrAfter, None),
        (25, Nearest, Some(20)),
    ];
    for (time, pick, picked) in cases {
        for (path, [first, second]) in &values {
            let expected = picked.map(|picked| Sample {
                time: picked,
                value: (if picked == 10 { first } else { second }).clone(),
            });
            let at = store.at(path, time, pick);
            assert_eq!(at, expected, "{path} at {time} {pick:?}");
        }
    }
    assert_eq!(store.at("x", 10, AtOrBefore), None);
}

#[test]
fn raw_samples_come_as_they_are_and_go_on_each_once() {
    // verifies REQ_LIB_QUERY_RAW
    let mut store = MemoryStore::default();
    let times = [10, 20, 20, 20, 30, 40, 50];
    let value = |k: usize| (k != 4).then_some(k as f64);
    for (k, time) in times.into_iter().enumerate() {
        let data = value(k).map_or(Data::Null, Data::Float);
        append(&mut store.traces, time, "a", data);
    }
    let sample = |k: usize| Sample {
        time: times[k],
        value: Datum::Number(value(k).map_or(Number::Null, Number::Float)),
    };
    let raw = |start, limit| store.raw("a", (start, 45), limit);
    // from 5 to 45 a page at a time, the three samples at 20 not split
    for limit in 3..=7 {
        let (mut got, mut start) = (Vec::new(), Some(5));
        while let Some(time) = start {
            let rows = raw(time, limit).unwrap();
            assert!(rows.samples.len() <= limit, "{limit}");
            got.extend(rows.samples);
            start = rows.more_from;
        }
        assert_eq!(got, (0..6).map(sample).collect::<Vec<_>>(), "{limit}");
    }
    let rows = |samples: &[usize], more_from| Rows {
        samples: samples.iter().map(|&k| sample(k)).collect(),
        more_from,
    };
    assert_eq!(raw(5, 3), Some(rows(&[0], Some(20))));
    // a limit that one time fills leaves out the rest of it
    assert_eq!(raw(15, 2), Some(rows(&[1, 2], Some(21))));
    assert_eq!(raw(46, 2), Some(rows(&[], None)));
    assert_eq!(store.raw("x", (0, 45), 2), None);
}

#[test]
fn runs_hold_a_value_until_it_changes_narrow_ones_merge_and_a_limit_stops_them() {
    // verifies REQ_LIB_QUERY_RUNS, REQ_VIS_STATES_NARROW
    let times = [0, 10, 20, 30, 33, 90, 91, 92, 100, 102];
    let keys = [0, 0, 1, 2, 1, 0, 1, 0, 1, 0].map(|key| (key < 2).then_some(key));
    // a text, a bool, an integer and two integers that share a float, alike
    type Kind = (&'static str, fn(u8) -> Data, fn(u8) -> Datum);
    let kinds: [Kind; 4] = [
        (
            "s",
            |k| Data::from(format!("s{k}").as_str()),
            |k| Datum::Text(format!("s{k}").into()),
        ),
        (
            "b",
            |k| Data::Bool(k == 1),
            |k| Datum::Number(Number::Bool(k == 1)),
        ),
        (
            "n",
            |k| Data::Int(k.into()),
            |k| Datum::Number(Number::Int(k.into())),
        ),
        (
            "big",
            |k| Data::Int((1 << 53) + i64::from(k)),
            |k| Datum::Number(Number::Int((1 << 53) + i64::from(k))),
        ),
    ];
    let mut store = MemoryStore::default();
    for (path, data, _) in kinds {
        for (time, key) in times.into_iter().zip(keys) {
            append(&mut store.traces, time, path, key.map_or(Data::Null, data));
        }
    }
    for (path, _, datum) in kinds {
        // the value of a run: `None` merged, `Some(None)` null
        let run = |start, end, value: Option<Option<u8>>| Run {
            start,
            end,
            value: value.map(|key| key.map_or(Datum::Number(Number::Null), datum)),
        };
        let runs = |min_width, range, limit| store.runs(path, range, min_width, limit).unwrap();
        let all: Vec<Run> = (times.iter().zip(keys).enumerate())
            .filter(|&(row, _)| row == 0 || keys[row - 1] != keys[row])
            .map(|(row, (&start, key))| {
                let end = (row + 1..times.len()).find(|&next| keys[next] != key);
                run(start, end.map(|next| times[next]), Some(key))
            })
            .collect();
        assert_eq!(all.len(), 9, "{path}");
        assert_eq!(runs(0, (0, 120), usize::MAX).runs, all, "{path}");
        // page by page, each run once
        for limit in 1..=4 {
            let (mut got, mut start) = (Vec::new(), Some(0));
            while let Some(time) = start {
                let page = runs(0, (time, 120), limit);
                assert!(page.runs.len() <= limit, "{path} {limit}");
                got.extend(page.runs);
                start = page.more_from;
            }
            assert_eq!(got, all, "{path} {limit}");
        }
        // narrow neighbours merge, a single narrow one keeps its value, nulls are gaps
        let merged = [&all[..4], &[run(90, Some(92), None)], &all[6..]].concat();
        assert_eq!(runs(5, (0, 120), usize::MAX).runs, merged, "{path}");
        // the run that holds on counts to the end of the range
        let ending = [&merged[..6], &[run(100, None, None)]].concat();
        assert_eq!(runs(5, (0, 103), usize::MAX).runs, ending, "{path}");
        // a narrow run still merges at the limit, the next one starts the next answer
        let limited = runs(5, (0, 120), 5);
        assert_eq!(
            (limited.runs, limited.more_from),
            (merged[..5].to_vec(), Some(92))
        );
    }
    assert_eq!(store.runs("x", (0, 120), 0, 9), None);
}

#[test]
fn pages_of_runs_split_no_time_unless_it_fills_one() {
    // verifies REQ_LIB_QUERY_RUNS, REQ_LIB_QUERY_RANGE
    let mut store = MemoryStore::default();
    let samples = [(1, "a"), (2, "b"), (3, "c"), (5, "d"), (5, "e"), (6, "f")];
    for (time, text) in samples.into_iter().chain([(7, "f"), (7, "g")]) {
        append(&mut store.traces, time, "s", Data::from(text));
    }
    let page = |start, limit| {
        let page = store.runs("s", (start, 9), 0, limit).unwrap();
        let texts: String = (page.runs.iter())
            .map(|run| match &run.value {
                Some(Datum::Text(text)) => &**text,
                value => panic!("{value:?}"),
            })
            .collect();
        (texts, page.more_from)
    };
    // the changes at 5 go whole to the next page, each run comes once
    assert_eq!(page(0, 4), ("abc".to_owned(), Some(5)));
    assert_eq!(page(5, 4), ("defg".to_owned(), None));
    // a limit that one time fills leaves out the rest of it, so that a reader gets on
    assert_eq!(page(5, 1), ("d".to_owned(), Some(6)));
    // a value that goes on into the time a page starts at was in the page before
    assert_eq!(page(0, 6), ("abcdef".to_owned(), Some(7)));
    assert_eq!(page(7, 1), ("g".to_owned(), None));
}

/// The `k`th sample of a trace of floats, integers beyond 2^53, texts or arrays of
/// three, as sent and as a query answers it.
fn kth(path: &str, k: u64) -> (Data, Datum) {
    let float = |value: Option<f64>| value.map_or(Number::Null, Number::Float);
    let null = (Data::Null, Datum::Number(Number::Null));
    match path {
        "f" if k.is_multiple_of(13) => null,
        "f" => (
            Data::Float(k as f64 / 2.0),
            Datum::Number(float(Some(k as f64 / 2.0))),
        ),
        "i" => {
            let value = (1 << 55) + k as i64;
            (Data::Int(value), Datum::Number(Number::Int(value)))
        }
        "s" if k.is_multiple_of(5) => null,
        "s" => {
            let text = format!("t{}", k % 7);
            (Data::String(text.clone()), Datum::Text(text.into()))
        }
        _ => {
            let values = [
                Some(k as f64),
                Some(-(k as f64)),
                (!k.is_multiple_of(11)).then_some(2.0),
            ];
            let data = values.map(|value| value.map_or(Data::Null, Data::Float));
            (
                Data::Array(data.to_vec()),
                Datum::Array(values.map(float).into()),
            )
        }
    }
}

#[test]
fn blocks_answer_as_a_plain_model_after_drops_and_late_samples() {
    // verifies REQ_MEM_BLOCKS_SAME
    const PATHS: [&str; 4] = ["f", "i", "s", "v"];
    let mut models: Vec<Vec<Sample>> = vec![Vec::new(); PATHS.len()];
    let late = |models: &mut Vec<Vec<Sample>>, k: u64, time: u64| {
        for (model, path) in models.iter_mut().zip(PATHS) {
            let at = model.partition_point(|sample| sample.time <= time);
            model.insert(
                at,
                Sample {
                    time,
                    value: kth(path, k).1,
                },
            );
        }
    };
    // the samples and one late across blocks, read back from a recording
    let mut recorder = crate::store::recording::Recorder::default();
    let mut record = |k: u64, time: u64| {
        for path in PATHS {
            let sample = crate::proto::Sample {
                timestamp: time,
                path: path.to_owned(),
                value: kth(path, k).0,
            };
            let frame = serde_cbor_2::to_vec(&crate::proto::Message::Sample(sample)).unwrap();
            recorder.push("o", &frame);
        }
    };
    for k in 0..2000 {
        record(k, 10 * k);
        late(&mut models, k, 10 * k);
    }
    record(5000, 7005);
    late(&mut models, 5000, 7005);
    let mut reader = crate::store::recording::FileReader::new(recorder.to_file()).unwrap();
    let mut store = MemoryStore::default();
    while !reader.read(|| true, &mut store) {}
    // a drop that leaves part of the first block, a late sample into it, and more
    store.traces.drop_before(3000);
    models
        .iter_mut()
        .for_each(|model| model.retain(|sample| sample.time >= 3000));
    for path in PATHS {
        append(&mut store.traces, 3005, path, kth(path, 5001).0);
    }
    late(&mut models, 5001, 3005);
    for k in 2000..2600 {
        for path in PATHS {
            append(&mut store.traces, 10 * k, path, kth(path, k).0);
        }
        late(&mut models, k, 10 * k);
    }

    for (path, model) in PATHS.into_iter().zip(&models) {
        let raw = store.raw(path, (0, u64::MAX), usize::MAX);
        assert_eq!(raw.unwrap().samples, *model, "{path}");
        for sample in model.iter().step_by(97) {
            for (time, pick) in [
                (sample.time, Pick::AtOrBefore),
                (sample.time - 1, Pick::AtOrAfter),
            ] {
                let at = store.at(path, time, pick);
                assert_eq!(at.as_ref(), Some(sample), "{path} {time} {pick:?}");
            }
        }
    }
    // the buckets of the numbers, as a plain pass over them gives
    for (path, model) in [("f", &models[0]), ("v", &models[3])] {
        let model: Model = (model.iter())
            .map(|sample| {
                let lanes = match &sample.value {
                    Datum::Number(number) => vec![*number],
                    Datum::Array(numbers) => numbers.to_vec(),
                    Datum::Text(_) => unreachable!("numbers only"),
                };
                let values = lanes
                    .iter()
                    .map(|number| Some(number.as_f64()).filter(|v| !v.is_nan()));
                (sample.time, values.collect())
            })
            .collect();
        let stop = model[model.len() - 1].0;
        let starts: Vec<u64> = (0..7).map(|i| i * (stop + 1) / 7).collect();
        let m4 = store.m4(path, (0, stop), Every::Count(7));
        assert_eq!(m4, Some(plain(&model, &starts, stop)), "{path}");
    }
}
