use super::*;
use crate::proto::Data;
use crate::store::Every;
use crate::store::MemoryStore;
use crate::store::query::engine::tests::{Model, lane, traces};
use crate::store::testing::{append, quantile};

/// A constant trace `c`, whose spread is 0, and a trace `p` of groups on one side of 0
/// each, which go past the hysteresis only in their middle, both added to `store`.
fn constant_and_pulses(store: &mut MemoryStore) -> (Model, Model) {
    let c: Model = (0..2000u64)
        .map(|k| (300 + 7 * k, vec![Some(-3.25)]))
        .collect();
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
    for (path, model) in [("c", &c), ("p", &p)] {
        for (time, values) in model {
            append(
                &mut store.traces,
                *time,
                path,
                Data::Float(values[0].unwrap()),
            );
        }
    }
    (c, p)
}

/// The mean, RMS and standard deviation of values with their weights, NaN without one,
/// by a plain sum over them.
fn plain(weighted: &[(f64, f64)]) -> [f64; 3] {
    let weight: f64 = weighted.iter().map(|(_, weight)| weight).sum();
    let mean = weighted.iter().map(|(value, w)| value * w).sum::<f64>() / weight;
    let variance = (weighted.iter())
        .map(|(value, w)| (value - mean).powi(2) * w)
        .sum::<f64>()
        / weight;
    [mean, (variance + mean * mean).sqrt(), variance.sqrt()]
}

/// The buckets of the aggregates of [`traces`]: whole groups, parts of groups, a late
/// sample and none.
const CASES: [(Every, (u64, u64)); 7] = [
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

/// Whether `actual` is `expected` but for rounding, also both NaN.
fn near(actual: f64, expected: f64) -> bool {
    (actual.is_nan() && expected.is_nan())
        || (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0)
}

#[test]
fn moments_cycles_and_histograms_are_those_of_a_plain_pass() {
    // verifies REQ_LIB_QUERY_AGGREGATES, REQ_LIB_QUERY_BOXES, REQ_LIB_QUERY_HISTOGRAM
    let (mut store, a, v, w) = traces();
    let bins = Bins {
        start: -60.0,
        width: 10.0,
        count: 12,
    };
    let within = Some((-50.0, 50.0));
    let (c, p) = constant_and_pulses(&mut store);
    let (v0, v1) = (lane(&v, 0), lane(&v, 1));
    let traces: [(&str, &Model); 6] = [
        ("a", &a),
        ("v[0]", &v0),
        ("v[1]", &v1),
        ("c", &c),
        ("w", &w),
        ("p", &p),
    ];
    for (every, (start, stop)) in CASES {
        for (path, model) in traces {
            let starts = store.m4(path, (start, stop), every).unwrap().starts;
            for (bucket, &first) in starts.iter().enumerate() {
                let next_start = starts.get(bucket + 1).copied();
                let end = next_start.map_or(stop, |next| next - 1);
                let rows: Vec<usize> = (0..model.len())
                    .filter(|&i| (first..=end).contains(&model[i].0))
                    .collect();
                // the time until the next sample, within the bucket, none for the newest
                let next_start = next_start.unwrap_or(stop);
                let until = |i: usize| {
                    model
                        .get(i + 1)
                        .map_or(0, |(time, _)| (*time).min(next_start))
                };
                let held = model.iter().rposition(|(time, _)| *time < first);
                let value = |i: usize| model[i].1[0].filter(|value| value.is_finite());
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
                let sums = moments(&store, path, (first, end), next_start).unwrap();
                for (sums, weighted) in sums.iter().zip([&counted, &timed]) {
                    let actual = sums
                        .mean_variance()
                        .map_or([f64::NAN; 3], |(mean, variance)| {
                            [mean, (variance + mean * mean).sqrt(), variance.sqrt()]
                        });
                    let expected = plain(weighted);
                    assert!(
                        actual.iter().zip(expected).all(|(&a, e)| near(a, e)),
                        "{path} {every:?} {first}: {actual:?} is not {expected:?}"
                    );
                }
                let values = rows.iter().map(|&i| model[i].1[0].unwrap_or(f64::NAN));
                assert_eq!(
                    histogram(&store, path, (first, end), &bins, within),
                    count(values, &bins, within),
                    "{path} {every:?} {first}"
                );
                // the cycles across the middle of the values and the one held into the
                // range, from that one to the sample after the range
                let into = held.filter(|&i| until(i) > first).and_then(value);
                let (min, max) = (counted.iter().map(|(value, _)| *value))
                    .chain(into)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                        (min.min(value), max.max(value))
                    });
                for linear in [false, true] {
                    let expected = (max > min).then(|| {
                        let length = seconds_since(first, end);
                        let hysteresis = (max - min) * HYSTERESIS;
                        let mut cycles =
                            Cycles::new((min + max) / 2.0, hysteresis, first, length, linear);
                        let from = rows[0].saturating_sub(1);
                        let to = (rows[rows.len() - 1] + 2).min(model.len());
                        for (time, values) in &model[from..to] {
                            cycles.add(*time, values[0].unwrap_or(f64::NAN));
                        }
                        cycles.cycles()
                    });
                    let actual = cycles(&store, path, (first, end), (min, max), linear);
                    assert_eq!(
                        actual,
                        expected.flatten(),
                        "{path} {every:?} {first} linear {linear}"
                    );
                }
            }
        }
    }
    // a whole array has no numbers to reduce
    assert!(moments(&store, "v", (0, u64::MAX), u64::MAX).is_none());
}

#[test]
fn quantiles_are_those_of_the_sorted_finite_values() {
    // verifies REQ_LIB_QUERY_QUANTILES
    let (mut store, a, _, _) = traces();
    // `a` has nulls, an infinite value, late samples and a drop
    let mut traces: Vec<(String, Vec<(u64, f64)>)> = vec![(
        "a".to_owned(),
        (a.iter())
            .map(|(time, values)| (*time, values[0].unwrap_or(f64::NAN)))
            .collect(),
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
            let samples: Vec<(u64, f64)> = (0..count)
                .map(|time| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (time, shape(name, (seed >> 11) as f64 / (1u64 << 53) as f64))
                })
                .collect();
            for &(time, value) in &samples {
                append(&mut store.traces, time, &path, Data::Float(value));
            }
            traces.push((path, samples));
        }
    }
    // not in order, so that a rank is placed between ranks placed before
    let qs = [0.5, 0.99, 0.01, 1.0, 0.25, 0.0, 0.75, 0.05, 0.95];
    // the whole range, and buckets that start and end in the middle of groups
    for (every, (start, stop)) in [
        (Every::All, (0, u64::MAX)),
        (Every::Count(3), (1234, 14_321)),
    ] {
        for (path, samples) in &traces {
            let starts = store.m4(path, (start, stop), every).unwrap().starts;
            for (bucket, &first) in starts.iter().enumerate() {
                let end = (starts.get(bucket + 1)).map_or(stop, |next| next - 1);
                let mut sorted: Vec<f64> = (samples.iter())
                    .filter(|(time, value)| (first..=end).contains(time) && value.is_finite())
                    .map(|(_, value)| *value)
                    .collect();
                sorted.sort_by(f64::total_cmp);
                let mut ranked = Ranked::new(finite(&store, path, (first, end)).unwrap());
                if sorted.is_empty() {
                    assert!(ranked.quantile(0.5).is_nan(), "{path} {every:?} {first}");
                    continue;
                }
                for q in qs {
                    let expected = quantile(&sorted, q);
                    assert_eq!(ranked.quantile(q), expected, "{path} {every:?} {first} {q}");
                }
            }
        }
    }
}
