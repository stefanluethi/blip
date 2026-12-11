use crate::proto::Data;
use crate::store::numbers::Number;
use crate::store::query::aggregate::{Cycles, HYSTERESIS, count};
use crate::store::testing::{append, receive};
use crate::store::time_base::seconds_since;
use crate::store::{
    Agg, Bins, Buckets, Column, Datum, Every, Fill, Match, MemoryStore, Pick, Rows, Run, Sample,
    Weight, from,
};

/// The samples of a trace as the test keeps them: time and a value per lane, `None`
/// for null.
type Model = Vec<(u64, Vec<Option<f64>>)>;

/// A float trace `a` with a spike, nulls, an infinite value, an empty stretch of time
/// and a late sample, an array trace `v` of two elements with nulls, and a staircase
/// `w` of a slow sine, all with the samples before 300 ns dropped, so that the first
/// block is a part one. The texts of `w` are the trace `t`.
fn traces() -> (MemoryStore, Model, Model, Model) {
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
            let second = (k % 97 != 5).then(|| -((k % 11) as f64));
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
        append(&mut store.traces, *time, "t", text(values[0]));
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
    append(&mut store.traces, 8433, "t", text(Some(-75.0)));
    let at = w.partition_point(|(t, _)| *t <= 8433);
    w.insert(at, (8433, vec![Some(-75.0)]));
    store.traces.drop_before(300);
    for model in [&mut a, &mut v, &mut w] {
        model.retain(|(time, _)| *time >= 300);
    }
    (store, a, v, w)
}

/// The text of a sample of `w` in `t`.
fn text(value: Option<f64>) -> Data {
    value.map_or(Data::Null, |value| Data::String(format!("l{value}")))
}

const AGGS: &[Agg] = &[
    Agg::Count,
    Agg::Gap,
    Agg::First,
    Agg::Last,
    Agg::Min,
    Agg::Max,
];

/// The buckets of `model` from `starts` to `stop` by a plain pass over its samples.
fn plain(model: &Model, starts: &[u64], stop: u64, fill: Fill) -> Buckets {
    let lanes = model[0].1.len();
    let mut buckets = Buckets {
        starts: Vec::new(),
        lanes,
        columns: AGGS
            .iter()
            .map(|agg| match agg {
                Agg::Count | Agg::Gap => Column::Values(Vec::new()),
                _ => Column::Selected(Vec::new()),
            })
            .collect(),
    };
    let number = |value: Option<f64>| value.map_or(Number::Null, Number::Float);
    for (i, &start) in starts.iter().enumerate() {
        let inside = |&&(time, _): &&(u64, Vec<Option<f64>>)| match starts.get(i + 1) {
            Some(&next) => (start..next).contains(&time),
            None => (start..=stop).contains(&time),
        };
        let samples: Vec<_> = model.iter().filter(inside).collect();
        let previous = model.iter().rfind(|(time, _)| *time < start);
        if samples.is_empty() && fill == Fill::None {
            continue;
        }
        buckets.starts.push(start);
        for lane in 0..lanes {
            let mut cells: Vec<(f64, Option<(u64, Number)>)> = Vec::new();
            if samples.is_empty() {
                let held = previous.filter(|_| fill == Fill::Previous);
                let value = held.map_or(f64::NAN, |_| 0.0);
                let selected = held.map(|(time, values)| (*time, number(values[lane])));
                cells = vec![(value, None); 2];
                cells.extend([(0.0, selected); 4]);
            } else {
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
                let select =
                    |sample: Option<(u64, f64)>| sample.map(|(t, v)| (t, Number::Float(v)));
                cells.push((finite.len() as f64, None));
                cells.push(((samples.len() - finite.len()) as f64, None));
                cells.push((0.0, select(finite.first().copied())));
                cells.push((0.0, select(finite.last().copied())));
                cells.push((0.0, select(extreme(|value, low| value < low))));
                cells.push((0.0, select(extreme(|value, high| value > high))));
            }
            for (column, (value, selected)) in buckets.columns.iter_mut().zip(cells) {
                match column {
                    Column::Values(values) => values.push(value),
                    Column::Selected(column) => column.push(selected),
                    _ => unreachable!("no other is asked"),
                }
            }
        }
    }
    buckets
}

fn buckets(
    store: &MemoryStore,
    path: &str,
    every: Every,
    range: (u64, u64),
    fill: Fill,
) -> Buckets {
    from(path)
        .range(range.0, range.1)
        .aggregate_window(every, AGGS)
        .fill(fill)
        .of(store)
        .data
        .unwrap()
}

#[test]
fn buckets_hold_what_a_plain_pass_over_the_samples_gives() {
    let (store, a, v, w) = traces();
    let lane = |model: &Model, lane: usize| -> Model {
        model
            .iter()
            .map(|(time, values)| (*time, vec![values[lane]]))
            .collect()
    };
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
        for fill in [Fill::None, Fill::Null, Fill::Previous] {
            for (path, model) in [("a", &a), ("v", &v), ("v[1]", &v1), ("w", &w)] {
                let stop = range.1;
                let answer = buckets(&store, path, every, range, fill);
                // compared as text, as NaN is not equal to itself
                assert_eq!(
                    format!("{answer:?}"),
                    format!("{:?}", plain(model, starts, stop, fill)),
                    "{path} {every:?} {range:?} {fill:?}"
                );
            }
        }
    }
    let empty = buckets(&store, "a", Every::All, (15_000, 34_000), Fill::None);
    assert!(empty.starts.is_empty() && empty.values(0).is_empty());
    // the spike, with its own time
    let all = buckets(&store, "a", Every::All, (0, u64::MAX), Fill::None);
    assert_eq!(all.selected(5), [Some((7000, Number::Float(1e6)))]);
    assert_eq!(all.values(1), [11.0]);
}

/// The mean, RMS and standard deviation of values with their weights, NaN without one,
/// by a plain sum over them.
fn moments(weighted: &[(f64, f64)]) -> [f64; 3] {
    let weight: f64 = weighted.iter().map(|(_, weight)| weight).sum();
    let mean = weighted.iter().map(|(value, w)| value * w).sum::<f64>() / weight;
    let variance = (weighted.iter())
        .map(|(value, w)| (value - mean).powi(2) * w)
        .sum::<f64>()
        / weight;
    [mean, (variance + mean * mean).sqrt(), variance.sqrt()]
}

#[test]
fn means_and_histograms_hold_what_a_plain_pass_over_the_samples_gives() {
    let (mut store, a, v, w) = traces();
    // a constant trace, whose spread is 0
    let c: Model = (0..2000u64)
        .map(|k| (300 + 7 * k, vec![Some(-3.25)]))
        .collect();
    for (time, _) in &c {
        append(&mut store.traces, *time, "c", Data::Float(-3.25));
    }
    // groups on one side of 0 each, which go past the hysteresis only in their middle
    let p: Model = (0..2048u64)
        .map(|k| {
            let value = match k % 512 {
                100 => -10.0,
                356 => 10.0,
                phase if phase < 256 => -1.0,
                _ => 1.0,
            };
            (300 + 10 * k, vec![Some(value)])
        })
        .collect();
    for (time, values) in &p {
        append(
            &mut store.traces,
            *time,
            "p",
            Data::Float(values[0].unwrap()),
        );
    }
    let bins = Bins {
        start: -60.0,
        width: 10.0,
        count: 12,
    };
    let (by_count, by_time) = (Weight::Count, Weight::Time);
    let aggs = [
        Agg::Mean(by_count),
        Agg::Rms(by_count),
        Agg::StdDev(by_count),
        Agg::Mean(by_time),
        Agg::Rms(by_time),
        Agg::StdDev(by_time),
        Agg::Histogram {
            bins,
            within: Some((-50.0, 50.0)),
        },
        Agg::MinAbove(-20.0),
        Agg::MaxBelow(30.0),
        Agg::Outside {
            low: -20.0,
            high: 30.0,
            resolution: 3.0,
        },
        Agg::Cycles { linear: false },
        Agg::Cycles { linear: true },
    ];
    let cases = [
        (Every::All, (0, u64::MAX)),
        // whole groups of 256 rows, the last ending with the range, and parts of groups
        (Every::All, (2560, 10_219)),
        (Every::Count(2), (1234, 14_321)),
        (Every::Count(5), (0, 49_999)),
        (
            Every::Step {
                step: 4000,
                offset: 1500,
            },
            (200, 50_000),
        ),
        // the late sample
        (Every::Count(3), (4000, 4010)),
        // no sample of `a` in the range
        (Every::All, (15_000, 34_000)),
    ];
    let near = |actual: f64, expected: f64| {
        (actual.is_nan() && expected.is_nan())
            || (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0)
    };
    for (every, (start, stop)) in cases {
        for (path, model) in [("a", &a), ("v", &v), ("c", &c), ("w", &w), ("p", &p)] {
            let query = from(path).range(start, stop).aggregate_window(every, &aggs);
            let answer = query.fill(Fill::Null).of(&store).data.unwrap();
            let lanes = model[0].1.len();
            for (bucket, &first) in answer.starts.iter().enumerate() {
                let next_start = answer.starts.get(bucket + 1).copied();
                let end = next_start.unwrap_or(stop);
                let inside =
                    |time: u64| time >= first && next_start.map_or(time <= stop, |n| time < n);
                let rows: Vec<usize> = (0..model.len()).filter(|&i| inside(model[i].0)).collect();
                // the time until the next sample, within the bucket, none for the newest
                let until = |i: usize| model.get(i + 1).map_or(0, |(time, _)| (*time).min(end));
                let held = model.iter().rposition(|(time, _)| *time < first);
                for lane in 0..lanes {
                    let value = |i: usize| model[i].1[lane].filter(|value| value.is_finite());
                    let counted: Vec<_> = (rows.iter())
                        .filter_map(|&i| Some((value(i)?, 1.0)))
                        .collect();
                    let mut timed: Vec<_> = held
                        .and_then(|i| Some((value(i)?, until(i).saturating_sub(first) as f64)))
                        .into_iter()
                        .collect();
                    timed.extend(rows.iter().filter_map(|&i| {
                        Some((value(i)?, until(i).saturating_sub(model[i].0) as f64))
                    }));
                    if timed.iter().all(|(_, weight)| *weight == 0.0) {
                        timed = counted.clone();
                    }
                    let expected = match rows.is_empty() {
                        true => [f64::NAN; 6],
                        false => {
                            let [count, time] = [moments(&counted), moments(&timed)];
                            [count[0], count[1], count[2], time[0], time[1], time[2]]
                        }
                    };
                    let at = bucket * lanes + lane;
                    for (column, expected) in expected.into_iter().enumerate() {
                        let actual = answer.values(column)[at];
                        assert!(
                            near(actual, expected),
                            "{path}[{lane}] {every:?} bucket {first} {:?}: {actual} is not {expected}",
                            aggs[column]
                        );
                    }
                    let values = rows.iter().map(|&i| model[i].1[lane].unwrap_or(f64::NAN));
                    let counts = count(values, &bins, Some((-50.0, 50.0)));
                    assert_eq!(
                        answer.histograms(6)[at],
                        counts,
                        "{path}[{lane}] {every:?} {first}"
                    );
                    // what a box plot takes: the ends of its whiskers and its outliers
                    let mut finite: Vec<f64> = counted.iter().map(|(value, _)| *value).collect();
                    finite.sort_by(f64::total_cmp);
                    let above = finite.iter().find(|&&value| value >= -20.0);
                    let below = finite.iter().rfind(|&&value| value <= 30.0);
                    let mut outside: Vec<f64> = Vec::new();
                    for &value in finite
                        .iter()
                        .filter(|&&value| !(-20.0..=30.0).contains(&value))
                    {
                        if outside.last().is_none_or(|last| value - last >= 3.0) {
                            outside.push(value);
                        }
                    }
                    let ends = [answer.values(7)[at], answer.values(8)[at]];
                    let expected = [above, below].map(|end| end.copied().unwrap_or(f64::NAN));
                    assert!(
                        ends.iter()
                            .zip(expected)
                            .all(|(&end, expected)| near(end, expected)),
                        "{path}[{lane}] {every:?} {first}: {ends:?} are not {expected:?}"
                    );
                    assert_eq!(
                        answer.lists(9)[at],
                        outside,
                        "{path}[{lane}] {every:?} {first}"
                    );
                    // the cycles across the middle of the values and the one held into
                    // the bucket, from that one to the sample after the bucket
                    let into = held.filter(|&i| until(i) > first).and_then(value);
                    let (min, max) = (counted.iter().map(|(value, _)| *value))
                        .chain(into)
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                            (min.min(value), max.max(value))
                        });
                    for (column, linear) in [(10, false), (11, true)] {
                        let expected = (max > min).then(|| {
                            let length = seconds_since(first, end);
                            let hysteresis = (max - min) * HYSTERESIS;
                            let mut cycles =
                                Cycles::new((min + max) / 2.0, hysteresis, first, length, linear);
                            let from = rows[0].saturating_sub(1);
                            let to = (rows[rows.len() - 1] + 2).min(model.len());
                            for (time, values) in &model[from..to] {
                                cycles.add(*time, values[lane].unwrap_or(f64::NAN));
                            }
                            cycles.cycles()
                        });
                        assert_eq!(
                            answer.cycles(column)[at],
                            expected.flatten(),
                            "{path}[{lane}] {every:?} {first} linear {linear}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn buckets_of_texts_count_them_and_no_range_or_step_has_no_answer() {
    let mut store = MemoryStore::default();
    for (time, text) in [(10, Some("on")), (20, None), (30, Some("off"))] {
        let value = text.map_or(Data::Null, |text| Data::String(text.into()));
        append(&mut store.traces, time, "s", value);
    }
    let texts = buckets(&store, "s", Every::All, (0, 100), Fill::None);
    assert_eq!((texts.values(0), texts.values(1)), (&[2.0][..], &[1.0][..]));
    assert_eq!(texts.selected(2), [None]);
    let answer = |every, (start, stop)| {
        let query = from("s").range(start, stop).aggregate_window(every, AGGS);
        query.of(&store).data
    };
    assert_eq!(answer(Every::Step { step: 0, offset: 0 }, (0, 100)), None);
    assert_eq!(answer(Every::All, (100, 0)), None);
    assert!(answer(Every::Count(0), (0, 100)).unwrap().starts.is_empty());
}

#[test]
fn the_sample_at_a_time_is_picked_as_it_is() {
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
            let query = from(path).at(time, pick);
            assert_eq!(query.of(&store).data, expected, "{path} at {time} {pick:?}");
        }
    }
    assert_eq!(from("x").at(10, AtOrBefore).of(&store).data, None);
    // a query reads its range only
    let mut query = from("n").at(15, AtOrBefore);
    query.range = (11, 20);
    assert_eq!(query.of(&store).data, None);
}

#[test]
fn raw_samples_come_as_they_are_and_go_on_each_once() {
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
    let raw = |start, limit| from("a").range(start, 45).raw(limit).of(&store).data;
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
    assert_eq!(from("x").range(0, 45).raw(2).of(&store).data, None);
}

#[test]
fn runs_hold_a_value_until_it_changes_narrow_ones_merge_and_a_limit_stops_them() {
    let times = [0, 10, 20, 30, 33, 90, 91, 92, 100, 102];
    let keys = [0, 0, 1, 2, 1, 0, 1, 0, 1, 0].map(|key| (key < 2).then_some(key));
    // a text, a bool and an integer, alike
    type Kind = (&'static str, fn(u8) -> Data, fn(u8) -> Datum);
    let kinds: [Kind; 3] = [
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
        let runs = |min_width, (start, stop), limit| {
            let query = from(path).range(start, stop).runs(min_width, limit);
            query.of(&store).data.unwrap()
        };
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
    assert_eq!(from("x").range(0, 120).runs(0, 9).of(&store).data, None);
}

#[test]
fn a_join_pairs_y_with_x_current_then_and_keeps_every_nth_with_the_newest() {
    let mut store = MemoryStore::default();
    let samples = [
        (1, "y", Data::Float(10.0)),
        (2, "x", Data::Float(1.0)),
        (2, "y", Data::Float(20.0)),
        (3, "y", Data::Float(30.0)),
        (4, "x", Data::Float(2.0)),
        (5, "y", Data::Null),
        (5, "s", Data::from("on")),
    ];
    for (time, path, data) in samples {
        append(&mut store.traces, time, path, data);
    }
    for time in 10..20 {
        append(
            &mut store.traces,
            time,
            "v",
            Data::Float((time - 10) as f64),
        );
    }
    let join = |x, y, (start, stop), max_points| {
        let points: Option<Vec<[f64; 2]>> = from(x)
            .range(start, stop)
            .join(y, max_points)
            .of(&store)
            .data;
        // NaN as `None`, to compare
        points.map(|points| {
            let value = |v: f64| (!v.is_nan()).then_some(v);
            points
                .iter()
                .map(|&[x, y]| [value(x), value(y)])
                .collect::<Vec<_>>()
        })
    };
    let (none, some) = (None, Some);
    let paired = [
        [none, some(10.0)],
        [some(1.0), some(20.0)],
        [some(1.0), some(30.0)],
        [some(2.0), none],
    ];
    assert_eq!(join("x", "y", (0, 9), 100), Some(paired.to_vec()));
    assert_eq!(join("x", "y", (3, 3), 100), Some(vec![paired[2]]));
    // of more than the number given every n-th, counted back from the newest
    for (max_points, kept) in [
        (10, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9][..]),
        (4, &[0, 3, 6, 9]),
        (3, &[1, 5, 9]),
        (1, &[9]),
        (0, &[]),
    ] {
        let points = kept.iter().map(|&k| [some(k as f64); 2]).collect();
        assert_eq!(
            join("v", "v", (0, 99), max_points),
            Some(points),
            "{max_points}"
        );
    }
    // texts and paths not held have none
    assert_eq!(join("x", "s", (0, 9), 100), None);
    assert_eq!(join("x", "z", (0, 9), 100), None);
}

#[test]
fn quantiles_lie_within_half_a_percent_in_rank_of_the_exact_ones() {
    use crate::store::digest::exact;
    let (mut store, a, _, _) = traces();
    // `a` has a late sample and a drop within the range
    let mut traces: Vec<(String, Vec<f64>)> = vec![(
        "a".to_owned(),
        (a.iter()).filter_map(|(_, values)| values[0]).collect(),
    )];
    // of a uniform `u` in [0, 1)
    let shape = |name: &str, u: f64| match name {
        "uniform" => 200.0 * u - 100.0,
        "skewed" => -(1.0 - u).ln(),
        "constant" => 2.5,
        _ => match u < 0.3 {
            true => -1.0,
            false => 4.0,
        },
    };
    let mut seed = 1u64;
    for name in ["uniform", "skewed", "constant", "levels"] {
        for count in [9, 1000, 2_000_000] {
            let path = format!("{name}{count}");
            let values: Vec<f64> = (0..count)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    shape(name, (seed >> 11) as f64 / (1u64 << 53) as f64)
                })
                .collect();
            for (time, &value) in (0u64..).zip(&values) {
                append(&mut store.traces, time, &path, Data::Float(value));
            }
            traces.push((path, values));
        }
    }
    let qs = [0.0, 0.01, 0.05, 0.25, 0.5, 0.75, 0.95, 0.99, 1.0];
    let aggs = qs.map(Agg::Quantile);
    for (path, mut values) in traces {
        values.retain(|value| value.is_finite());
        values.sort_by(f64::total_cmp);
        let query = from(&path).range(0, u64::MAX);
        let answer = query
            .aggregate_window(Every::All, &aggs)
            .of(&store)
            .data
            .unwrap();
        for (column, q) in qs.into_iter().enumerate() {
            let estimate = answer.values(column)[0];
            let (low, high) = match q {
                0.0 | 1.0 => (exact(&values, q), exact(&values, q)),
                _ => (exact(&values, q - 0.005), exact(&values, q + 0.005)),
            };
            assert!(
                (low..=high).contains(&estimate),
                "{path} {q}: {estimate} is not within {low}..={high}"
            );
        }
    }
}

#[test]
fn merged_digests_of_chunks_lie_within_half_a_percent_after_drops_and_late_samples() {
    use crate::store::digest::{CHUNK, exact};
    use crate::store::traces::Samples;
    let mut store = MemoryStore::default();
    // skewed values on a slow drift, so that the chunks differ
    let mut seed = 7u64;
    let mut model: Vec<(u64, f64)> = (0..70 * CHUNK as u64 + 5000)
        .map(|k| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let u = (seed >> 11) as f64 / (1u64 << 53) as f64;
            (10 * k, -(1.0 - u).ln() + k as f64 / 100_000.0)
        })
        .collect();
    for &(time, value) in &model {
        append(&mut store.traces, time, "q", Data::Float(value));
    }
    let built = |store: &MemoryStore| match store.traces.resolve("q").unwrap().0.samples {
        Samples::Numbers(numbers) => numbers.built_digests(),
        _ => unreachable!("a float trace"),
    };
    let qs = [0.0, 0.01, 0.05, 0.25, 0.5, 0.75, 0.95, 0.99, 1.0];
    let check = |store: &MemoryStore, model: &[(u64, f64)]| {
        // all, and from inside the second chunk held to inside the last but one
        let end = model.last().unwrap().0;
        for (a, b) in [
            (0, u64::MAX),
            (model[CHUNK + 5000].0, end - 10 * CHUNK as u64),
        ] {
            let mut values: Vec<f64> = (model.iter())
                .filter(|(time, _)| (a..=b).contains(time))
                .map(|(_, value)| *value)
                .collect();
            values.sort_by(f64::total_cmp);
            let aggs = qs.map(Agg::Quantile);
            let query = from("q").range(a, b).aggregate_window(Every::All, &aggs);
            let answer = query.of(store).data.unwrap();
            for (column, q) in qs.into_iter().enumerate() {
                let estimate = answer.values(column)[0];
                let (low, high) = match q {
                    0.0 | 1.0 => (exact(&values, q), exact(&values, q)),
                    _ => (exact(&values, q - 0.005), exact(&values, q + 0.005)),
                };
                assert!(
                    (low..=high).contains(&estimate),
                    "{a}..{b} {q}: {estimate} is not within {low}..={high}"
                );
            }
        }
    };
    // asked for, the digests are kept from the next count of the memory on, which
    // reserves them: 71 chunks of at most 501 centroids of 16 bytes, also at a frame of
    // a session that takes in nothing
    check(&store, &model);
    assert_eq!(built(&store), None);
    let before = store.memory_used();
    let mut session = crate::store::session::Session::new(store);
    session.update(0.0);
    let mut store = std::mem::take(&mut session.store);
    assert!(store.memory_used() - before >= 71 * 501 * 16);
    assert_eq!(built(&store), Some(vec![false; 71]));
    check(&store, &model);
    assert_eq!(built(&store), Some((0..71).map(|c| c < 70).collect()));
    // a drop that leaves part of the second chunk, and a late outlier three chunks
    // back: the digests of both and of the chunks after the late one are built anew
    let cut = model[CHUNK + 100].0;
    store.traces.drop_before(cut);
    model.retain(|(time, _)| *time >= cut);
    let late = (model[model.len() - 3 * CHUNK].0 + 5, 1e3);
    append(&mut store.traces, late.0, "q", Data::Float(late.1));
    let at = model.partition_point(|(time, _)| *time <= late.0);
    model.insert(at, late);
    let late_chunk = (CHUNK + 100 + at) / CHUNK;
    assert_eq!(
        built(&store),
        Some((1..71).map(|c| c > 1 && c < late_chunk).collect())
    );
    check(&store, &model);
    assert_eq!(
        built(&store),
        Some((1..71).map(|c| c > 1 && c < 70).collect())
    );
}

#[test]
fn the_first_match_from_the_start_of_the_range_on_is_found() {
    use crate::store::triggers::{Edge, State};
    let mut store = MemoryStore::default();
    let text = |text: &str| Data::String(text.into());
    let array = |a: f64| Data::Array(vec![Data::Float(a), Data::Float(5.)]);
    let x = [
        Data::Float(0.),
        Data::Float(1.),
        Data::Null,
        Data::Float(3.),
        Data::Float(1.),
    ];
    let traces = [
        ("x", x.to_vec()),
        ("b", vec![Data::Bool(false), Data::Bool(true)]),
        ("s", vec![text("idle"), text("run")]),
        ("i", vec![Data::Int(0), Data::Int(1)]),
        ("v", vec![array(0.), array(3.)]),
    ];
    for (path, values) in traces {
        for (time, value) in (10..).step_by(10).zip(values) {
            append(&mut store.traces, time, path, value);
        }
    }
    receive(
        &mut store,
        "",
        &crate::proto::Message::TraceMetadata(crate::proto::TraceMetadata {
            path: "i".into(),
            labels: [(0, "idle".to_owned()), (1, "run".to_owned())].into(),
            ..Default::default()
        }),
    );
    let crosses = |level, edge| Match::Crosses {
        level,
        edge,
        before: None,
    };
    let from_5 = |level, edge| Match::Crosses {
        level,
        edge,
        before: Some(5.),
    };
    let number = |number| Match::Equals(State::Number(number));
    let state = |text: &str| Match::Equals(State::Text(text.to_owned()));
    let (rising, falling) = (Edge::Rising, Edge::Falling);
    // x: 0 at 10, 1 at 20, null at 30, 3 at 40, 1 at 50
    let rows = [
        ("x", crosses(2., rising), (0, 99), Some(40)),
        ("x", crosses(2., rising), (40, 99), Some(40)),
        ("x", crosses(2., rising), (41, 99), None),
        ("x", crosses(2., rising), (0, 39), None),
        ("x", crosses(1., rising), (0, 99), Some(20)),
        ("x", crosses(2., falling), (0, 99), Some(50)),
        ("x", crosses(5., rising), (0, 99), None),
        // a number the store holds wins over the one given, which counts without one
        ("x", from_5(2., rising), (40, 99), Some(40)),
        ("x", from_5(2., falling), (0, 99), Some(10)),
        ("x", number(1.), (0, 99), Some(20)),
        ("x", number(1.), (21, 99), Some(50)),
        ("x", state("run"), (0, 99), None),
        ("b", number(1.), (0, 99), Some(20)),
        ("b", number(0.), (10, 99), Some(10)),
        ("s", state("run"), (0, 99), Some(20)),
        ("s", state("run"), (20, 20), Some(20)),
        ("s", number(1.), (0, 99), None),
        ("i", state("run"), (0, 99), Some(20)),
        ("i", state("idle"), (11, 99), None),
        ("v[0]", crosses(2., rising), (0, 99), Some(20)),
        ("v", crosses(2., rising), (0, 99), None),
        ("none", number(1.), (0, 99), None),
    ];
    for (path, condition, (start, stop), expected) in rows {
        let hit = from(path).range(start, stop).find(&condition).of(&store);
        assert_eq!(hit.data, expected, "{path} {condition:?} {start}..={stop}");
    }
}

#[test]
fn finds_and_runs_over_whole_groups_hold_what_a_plain_pass_gives() {
    use crate::store::triggers::{Edge, State};
    let (store, _, _, w) = traces();
    let samples: Vec<(u64, f64)> = (w.iter())
        .map(|(time, values)| (*time, values[0].unwrap_or(f64::NAN)))
        .collect();
    let same = |a: f64, b: f64| a == b || a.is_nan() && b.is_nan();
    let crosses = |level, edge| Match::Crosses {
        level,
        edge,
        before: None,
    };
    let number = |number| Match::Equals(State::Number(number));
    let state = |text: &str| Match::Equals(State::Text(text.to_owned()));
    let conditions = [
        crosses(10.0, Edge::Rising),
        crosses(-40.0, Edge::Falling),
        crosses(100.0, Edge::Rising),
        number(25.0),
        number(-75.0),
        number(7.0),
        state("l25"),
        state("l-75"),
    ];
    for (start, stop) in [
        (0, u64::MAX),
        (1234, 20_001),
        (8001, 30_000),
        (20_000, 20_000),
    ] {
        let first = samples.partition_point(|(time, _)| *time < start);
        let end = samples.partition_point(|(time, _)| *time <= stop);
        for condition in &conditions {
            // a crossing at the start comes from the last number before the range
            let mut before = (samples[..first].iter().rev())
                .find(|(_, value)| !value.is_nan())
                .map(|(_, value)| *value);
            let found = samples[first..end]
                .iter()
                .find(|&&(_, value)| match condition {
                    Match::Crosses { level, edge, .. } if !value.is_nan() => {
                        let crossed = before.is_some_and(|before| match edge {
                            Edge::Rising => before < *level && value >= *level,
                            Edge::Falling => before > *level && value <= *level,
                        });
                        before = Some(value);
                        crossed
                    }
                    Match::Crosses { .. } => false,
                    Match::Equals(State::Number(number)) => value == *number,
                    Match::Equals(State::Text(text)) => format!("l{value}") == *text,
                });
            let path = match condition {
                Match::Equals(State::Text(_)) => "t",
                _ => "w",
            };
            let hit = from(path).range(start, stop).find(condition).of(&store);
            let expected = found.map(|(time, _)| *time);
            assert_eq!(hit.data, expected, "{condition:?} {start}..={stop}");
        }
        // each run until the next value, or the sample after the range
        let runs = (first..end).filter(|&i| i == first || !same(samples[i - 1].1, samples[i].1));
        for path in ["w", "t"] {
            let datum = |value: f64| match (path, value.is_nan()) {
                (_, true) => Datum::Number(Number::Null),
                ("w", false) => Datum::Number(Number::Float(value)),
                _ => Datum::Text(format!("l{value}").into()),
            };
            let expected: Vec<Run> = (runs.clone())
                .map(|i| {
                    let (time, value) = samples[i];
                    let next = (i + 1..end).find(|&next| !same(samples[next].1, value));
                    Run {
                        start: time,
                        end: samples.get(next.unwrap_or(end)).map(|(time, _)| *time),
                        value: Some(datum(value)),
                    }
                })
                .collect();
            let answer = from(path).range(start, stop).runs(0, usize::MAX).of(&store);
            assert_eq!(
                answer.data.unwrap().runs,
                expected,
                "{path} {start}..={stop}"
            );
        }
    }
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
        let raw = from(path).range(0, u64::MAX).raw(usize::MAX).of(&store);
        assert_eq!(raw.data.unwrap().samples, *model, "{path}");
        for sample in model.iter().step_by(97) {
            for (time, pick) in [
                (sample.time, Pick::AtOrBefore),
                (sample.time - 1, Pick::AtOrAfter),
            ] {
                let at = from(path).at(time, pick).of(&store).data;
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
        let answer = buckets(&store, path, Every::Count(7), (0, stop), Fill::None);
        let plain = plain(&model, &starts, stop, Fill::None);
        assert_eq!(format!("{answer:?}"), format!("{plain:?}"), "{path}");
    }
}

#[test]
fn a_cut_carried_from_the_one_before_starts_where_a_division_puts_it() {
    use super::{Cuts, Every};
    for (every, range) in [
        (Every::Count(7), (5, 104)),
        (Every::Count(2400), (3, 1_000_000_002)),
        (Every::Count(3), (0, u64::MAX)),
        (Every::Step { step: 7, offset: 3 }, (10, 100)),
    ] {
        let cuts = Cuts::new(every, range).expect("cuts");
        let mut cut = cuts.cut(0);
        while cut.index + 1 < cuts.count {
            cut = cuts.next(cut);
            let divided = cuts.cut(cut.index);
            let carried = (cut.quotient, cut.remainder);
            let expected = (divided.quotient, divided.remainder);
            assert_eq!(carried, expected, "{every:?} cut {}", cut.index);
        }
    }
}
