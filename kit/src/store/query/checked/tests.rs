use super::*;
use crate::store::numbers::Number;
use crate::store::{Datum, Run, Sample};

/// Buckets of `lanes` lanes that start at `starts`, each entry a sample at the start
/// of its bucket with the start plus its lane as the value.
fn buckets(starts: &[u64], lanes: usize) -> M4 {
    let selected: Vec<_> = (0..starts.len() * lanes)
        .map(|i| {
            let start = starts[i / lanes];
            Some((start, Number::Uint(start + (i % lanes) as u64)))
        })
        .collect();
    let counts: Vec<u64> = selected.iter().map(|_| 1).collect();
    M4 {
        starts: starts.to_vec(),
        lanes,
        first: selected.clone(),
        min: selected.clone(),
        max: selected.clone(),
        last: selected,
        count: counts.clone(),
        gaps: counts,
    }
}

#[test]
fn a_wrong_answer_is_taken_as_far_as_it_fits() {
    // verifies REQ_LIB_QUERY_CHECKED
    let mut short = buckets(&[0, 10, 20], 2);
    short.max.pop();
    let cases = [
        (buckets(&[0, 10, 20], 2), 2, Some(buckets(&[0, 10, 20], 2))),
        // other lanes than the reader expects
        (buckets(&[0, 10, 20], 2), 1, None),
        // a list short of one entry
        (short, 2, Some(buckets(&[0, 10], 2))),
        // a start going back
        (
            buckets(&[0, 20, 10, 30], 1),
            1,
            Some(buckets(&[0, 20, 30], 1)),
        ),
    ];
    for (answer, lanes, fits) in cases {
        assert_eq!(fitting(answer.clone(), lanes), fits, "{answer:?}");
    }
    // raw samples and runs going back
    let sample = |time| Sample {
        time,
        value: Datum::Number(Number::Null),
    };
    let mut samples = [1, 2, 2, 1, 3].map(sample).to_vec();
    in_order(&mut samples, |sample| sample.time);
    assert_eq!(samples, [1, 2, 2, 3].map(sample));
    let run = |start| Run {
        start,
        end: None,
        value: None,
    };
    let mut runs = [5, 3, 6].map(run).to_vec();
    in_order(&mut runs, |run| run.start);
    assert_eq!(runs, [5, 6].map(run));
    // parts of a pass: in order, a value short, times going back
    let parts: [(&[u64], &[f64]); 3] = [
        (&[1, 2, 2], &[1.0, 2.0, 3.0]),
        (&[3, 4], &[4.0]),
        (&[2, 5, 4, 6], &[5.0, 6.0, 7.0, 8.0]),
    ];
    let (mut last, mut scanned) = (0, Vec::new());
    for (times, values) in parts {
        part(&mut last, times, values, &mut |times, values| {
            assert_eq!(times.len(), values.len());
            scanned.extend(times.iter().copied().zip(values.iter().copied()));
        });
    }
    let fits = [(1, 1.0), (2, 2.0), (2, 3.0), (3, 4.0), (5, 6.0), (6, 8.0)];
    assert_eq!(scanned, fits);
}
