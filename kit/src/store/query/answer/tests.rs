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
    use crate::store::{Every, M4, MemoryStore, from};
    let mut store = MemoryStore::default();
    for value in [0.0, 100.0, 0.0] {
        append(&mut store.traces, 5, "x", Data::Float(value));
    }
    let buckets = from("x").range(0, 10).aggregate_window(Every::All, M4);
    let curve = buckets.of(&store).data.unwrap().curve(0);
    assert_eq!(curve, [[5e-9, 0.0], [5e-9, 100.0], [5e-9, 0.0]]);
}
