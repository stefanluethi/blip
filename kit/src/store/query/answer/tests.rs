use super::*;

#[test]
fn a_value_is_written_with_its_shape_digits_format_and_labels() {
    // verifies REQ_META_FORMATS, REQ_META_LABELS
    use DisplayFormat::{Default, Hex, Labels as Labelled};
    let labels = Labels::from([(1, "on".to_owned())]);
    let write = |value: Datum, shape: &[usize], max_len, digits, format| {
        value.format(shape, max_len, digits, format, Some(&labels))
    };
    let array = |numbers: &[Number]| Datum::Array(numbers.into());
    let matrix = || array(&[0.5, 1.0, 2.0, 3.0, 4.0, 5.0].map(Number::Float));
    let (number, pi) = (Datum::Number, Number::Float(0.031_414_634_623_640_13));
    let written = [
        write(matrix(), &[2, 3], 8, None, Default),
        write(matrix(), &[2, 3], 2, None, Default),
        write(matrix(), &[2, 3], 1, None, Default),
        write(
            array(&[Number::Uint(10), Number::Uint(255)]),
            &[2],
            8,
            None,
            Hex,
        ),
        write(
            array(&[Number::Uint((1 << 53) + 1)]),
            &[1],
            8,
            None,
            Default,
        ),
        write(array(&[]), &[0], 8, None, Default),
        write(Datum::Text("on".into()), &[], 8, None, Default),
        // a null text is a null
        write(number(Number::Null), &[], 8, None, Labelled),
        write(number(Number::Uint(7)), &[], 8, Some(2), Default),
        write(number(Number::Uint(1)), &[], 8, None, Labelled),
        write(number(Number::Uint(1)), &[], 8, None, Default),
        write(number(pi), &[], 8, Some(6), Default),
        write(number(pi), &[], 8, None, Default),
    ];
    assert_eq!(
        written,
        [
            "[[0.5, 1, 2],\n [  3, 4, 5]]",
            "[[0.5, 1, …],\n [  3, 4, …]]",
            "[[0.5, …],\n …]",
            "[0xa, 0xff]",
            "[9007199254740993]",
            "[]",
            "on",
            "null",
            "7",
            "on",
            "1",
            "0.0314146",
            "0.03141463462364013",
        ]
    );
}

#[test]
fn arrays_are_formatted_with_a_line_per_row() {
    // verifies REQ_LIB_QUERY_AT
    let format = |value: f64| value.to_string();
    assert_eq!(
        format_array(&[3], &[1.0, 20.0, 3.0], 8, &format),
        "[1, 20, 3]"
    );
    assert_eq!(
        format_array(&[2, 2, 1], &[1.0, 2.0, 3.0, 40.0], 8, &format),
        "[[[ 1],\n  [ 2]],\n\n [[ 3],\n  [40]]]"
    );
    assert_eq!(format_array(&[0], &[], 8, &format), "[]");
}

#[cfg(any(feature = "widgets", feature = "mcp"))]
#[test]
fn a_curve_keeps_a_spike_among_samples_of_one_time() {
    // verifies REQ_VIS_PLOT_M4, REQ_VIS_PLOT_SPARSE
    use crate::proto::Data;
    use crate::store::testing::append;
    use crate::store::{Every, MemoryStore, Store};
    let mut store = MemoryStore::default();
    for value in [0.0, 100.0, 0.0] {
        append(&mut store.traces, 5, "x", Data::Float(value));
    }
    let m4 = store.m4("x", (0, 10), Every::All).unwrap();
    let curve = m4.curve((&store, "x"), 10, 0);
    assert_eq!(curve, [[5e-9, 0.0], [5e-9, 100.0], [5e-9, 0.0]]);
}

#[cfg(any(feature = "widgets", feature = "mcp"))]
#[test]
fn a_null_breaks_a_curve_of_buckets_where_it_is_among_the_values() {
    // verifies REQ_VIS_PLOT_M4
    use crate::proto::Data;
    use crate::store::testing::append;
    use crate::store::{Every, MemoryStore, Store};
    const S: u64 = 1_000_000_000;
    // samples in buckets of 10 s, the last value after an empty one, and their curve
    type Points = &'static [(u64, Option<f64>)];
    let cases: [(Points, Points); 5] = [
        // the last of its bucket: no line across the time without samples after it
        (
            &[(1, Some(1.0)), (12, Some(2.0)), (13, None), (35, Some(3.0))],
            &[(1, Some(1.0)), (12, Some(2.0)), (13, None), (35, Some(3.0))],
        ),
        // the first: the line goes on after it
        (
            &[(1, Some(1.0)), (12, None), (13, Some(2.0)), (35, Some(3.0))],
            &[(1, Some(1.0)), (12, None), (13, Some(2.0)), (35, Some(3.0))],
        ),
        // among the values: the lines to and from the bucket stay
        (
            &[(1, Some(1.0)), (12, Some(2.0)), (13, None), (14, Some(4.0))],
            &[(1, Some(1.0)), (12, Some(2.0)), (12, None), (14, Some(4.0))],
        ),
        // at both ends, also of the last bucket
        (
            &[(32, None), (33, Some(2.0)), (34, None)],
            &[(32, None), (33, Some(2.0)), (34, None)],
        ),
        // a bucket of nulls only
        (
            &[(1, Some(1.0)), (12, None), (13, None), (35, Some(3.0))],
            &[(1, Some(1.0)), (10, None), (35, Some(3.0))],
        ),
    ];
    for (samples, expected) in cases {
        let mut store = MemoryStore::default();
        for &(second, value) in samples {
            let value = value.map_or(Data::Null, Data::Float);
            append(&mut store.traces, second * S, "x", value);
        }
        let every = Every::Step {
            step: 10 * S,
            offset: 0,
        };
        let m4 = store.m4("x", (0, 39 * S), every).unwrap();
        let curve = m4.curve((&store, "x"), 39 * S, 0);
        let points: Vec<(u64, Option<f64>)> = (curve.into_iter())
            .map(|[x, y]| (x as u64, Some(y).filter(|y| !y.is_nan())))
            .collect();
        assert_eq!(points, expected, "{samples:?}");
    }
}
