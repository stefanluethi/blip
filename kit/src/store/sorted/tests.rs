use super::*;

const TS: [u64; 4] = [10, 20, 20, 30];

#[test]
fn between_leaves_out_the_end() {
    let time = |&t: &u64| t;
    assert_eq!(between_by(&TS, (20, 30), time), 1..3);
    assert_eq!(between_by(&TS, (10, 10), time), 0..0);
    assert_eq!(between_by(&TS, (30, 20), time), 3..3);
    assert_eq!(between_by(&TS, (0, 100), time), 0..4);
}

#[test]
fn upper_bound_by_reads_the_key() {
    let items = [(1, 'a'), (2, 'b'), (2, 'c'), (5, 'd')];
    assert_eq!(upper_bound_by(&items, 2, |item| item.0), 3);
    assert_eq!(lower_bound_by(&items, 2, |item| item.0), 1);
}
