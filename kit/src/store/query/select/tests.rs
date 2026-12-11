use super::*;
use crate::proto::Data;
use crate::store::testing::append;
use crate::store::{MemoryStore, Store};

#[test]
fn a_chain_gives_the_query_and_the_type_of_its_answer() {
    // verifies REQ_LIB_QUERY_BUILDER, REQ_LIB_QUERY_CHECKED, REQ_LIB_QUERY_RAW, REQ_LIB_QUERY_TYPED
    let query = from("a")
        .range(1, 2)
        .aggregate_window(Every::Count(3), M4)
        .fill(Fill::Previous);
    assert_eq!((query.path, query.range), ("a", (1, 2)));
    let fill = Fill::Previous;
    let every = Every::Count(3);
    assert_eq!(
        query.select,
        Select::Buckets {
            every,
            aggs: M4,
            fill
        }
    );
    let raw = from("a").range(1, 2).raw(3);
    assert_eq!((raw.range, raw.select), ((1, 2), Select::Raw { limit: 3 }));
    let runs = from("a").range(1, 2).runs(4, 5);
    let (min_width, limit) = (4, 5);
    assert_eq!(
        (runs.range, runs.select),
        ((1, 2), Select::Runs { min_width, limit })
    );
    let join = from("a").range(1, 2).join("b", 6);
    let (y, max_points) = ("b", 6);
    assert_eq!((join.path, join.range), ("a", (1, 2)));
    assert_eq!(join.select, Select::Join { y, max_points });
    let at = from("a").at(5, Pick::Nearest);
    assert_eq!(at.range, (0, u64::MAX));
    assert_eq!(
        at.select,
        Select::At {
            time: 5,
            pick: Pick::Nearest
        }
    );

    let mut store = MemoryStore::default();
    append(&mut store.traces, 5, "a", Data::Float(2.0));
    let known: &dyn Store = &store;
    let buckets: Loaded<Option<Buckets>> = query.of(known);
    // two buckets in two nanoseconds, kept empty by the fill
    assert_eq!(buckets.data.unwrap().starts, [1, 2]);
    let sample: Loaded<Option<Sample>> = at.of(&store);
    let sample = sample.data.unwrap();
    assert_eq!(sample.time, 5);
    // the untyped query gives the same in an `Answer`
    let answer: Loaded<Option<Answer>> = at.untyped().of(known);
    assert_eq!(answer, Loaded::complete(Some(Answer::Sample(sample))));

    let condition = Match::Equals(State::Number(2.0));
    let find = from("a").range(1, 9).find(&condition);
    assert_eq!((find.path, find.range), ("a", (1, 9)));
    assert_eq!(find.select, Select::Find(&condition));
    let hit: Loaded<Option<u64>> = find.of(known);
    assert_eq!(hit.data, Some(5));
}
