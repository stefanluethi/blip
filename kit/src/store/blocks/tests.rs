use super::*;

/// The rows of `blocks` as a plain vector.
fn rows(blocks: &Blocks<u64>) -> Vec<Vec<u64>> {
    (0..blocks.len())
        .map(|row| blocks.row(row).to_vec())
        .collect()
}

#[test]
fn rows_stay_in_order_through_drops_and_late_rows_as_in_a_plain_vector() {
    // verifies REQ_MEM_BLOCKS_SAME
    // one lane, three (not a power of two) and wider than a block
    for lanes in [1, 3, 600] {
        let (mut blocks, mut plain) = (Blocks::new(lanes), Vec::<Vec<u64>>::new());
        let per_block = 1 << blocks.shift;
        for k in 0..5000u64 {
            let row: Vec<u64> = (0..lanes as u64).map(|lane| 1000 * k + lane).collect();
            blocks.push(row.iter().copied());
            plain.push(row);
            let late = match k % 1000 {
                // into the part one first block, across a boundary, within the last block
                250 => Some(1),
                500 => Some(plain.len().saturating_sub(per_block + 2)),
                750 => Some(plain.len() - 2),
                _ => None,
            };
            if let Some(at) = late {
                blocks.rotate_tail(at);
                plain[at..].rotate_right(1);
                assert_eq!(rows(&blocks), plain, "{lanes} lanes, late to {at}");
            }
            if k % 1000 == 999 {
                let dropped = plain.len() / 3;
                blocks.drop_front(dropped);
                plain.drain(..dropped);
                assert_eq!(rows(&blocks), plain, "{lanes} lanes, {dropped} dropped");
            }
        }
        assert_eq!(rows(&blocks), plain, "{lanes} lanes");
    }
}

#[test]
fn walks_over_a_range_read_the_rows_block_by_block_as_by_row() {
    // verifies REQ_MEM_BLOCKS_SAME
    // one lane beside three, which hold fewer rows a block, the first 100 dropped
    let (mut one, mut three) = (Blocks::<u64>::new(1), Blocks::<u64>::new(3));
    for k in 0..2000u64 {
        one.push([k]);
        three.push([10 * k, 10 * k + 1, 10 * k + 2]);
    }
    one.drop_front(100);
    three.drop_front(100);
    for rows in [0..0, 5..6, 0..1900, 300..1500, 411..412] {
        let lane: Vec<_> = three.lane(rows.clone(), 2).copied().collect();
        let by_row: Vec<_> = rows.clone().map(|row| three.row(row)[2]).collect();
        assert_eq!(lane, by_row, "{rows:?}");
        let beside: Vec<_> = (one.beside(&three, rows.clone()))
            .flat_map(|(one, three)| one.iter().zip(three.as_chunks::<3>().0))
            .map(|(&one, three)| (one, three.to_vec()))
            .collect();
        let by_row: Vec<_> = (rows.clone())
            .map(|row| (one[row], three.row(row).to_vec()))
            .collect();
        assert_eq!(beside, by_row, "{rows:?}");
    }
}

#[test]
fn a_new_block_is_counted_before_the_row_that_takes_it_and_a_drop_frees_whole_ones() {
    // verifies REQ_MEM_BLOCKS_NOCOPY
    let mut blocks = Blocks::<u64>::new(1);
    assert_eq!(blocks.count(0).rows, 0);
    blocks.push([0]);
    let count = blocks.count(0);
    assert_eq!((count.rows, count.next), (511, count.heap));
    for t in 1..512 {
        blocks.push([t]);
    }
    let count = blocks.count(0);
    assert_eq!((count.rows, count.next), (0, count.heap + 4096));
    assert_eq!(blocks.count(300).heap, count.heap);
    assert_eq!(blocks.count(512).heap, count.heap - 4096);
    blocks.push([512]);
    blocks.drop_front(512);
    assert_eq!(blocks.count(0).heap, count.heap);
}

#[test]
fn bounds_and_gallop_search_across_blocks_after_a_drop() {
    // verifies REQ_MEM_BLOCKS_SAME
    // equal times in threes over several blocks, the first 100 dropped
    let plain: Vec<u64> = (0..3000).map(|i| i / 3).collect();
    let mut times = Blocks::new(1);
    for &t in &plain {
        times.push([t]);
    }
    times.drop_front(100);
    let plain = &plain[100..];
    for t in 0..1010 {
        let lower = plain.partition_point(|&time| time < t);
        assert_eq!(times.lower_bound(t), lower, "{t}");
        assert_eq!(
            times.upper_bound(t),
            plain.partition_point(|&time| time <= t),
            "{t}"
        );
        for guess in [0, 1, 7, 500, 2899, 2900, 5000] {
            assert_eq!(times.gallop(guess, t), lower, "guess {guess}, t {t}");
        }
    }
    // all dropped, then a row taken anew in the block of the dropped ones
    times.drop_front(times.len());
    assert_eq!((times.lower_bound(0), times.upper_bound(u64::MAX)), (0, 0));
    times.push([5]);
    assert_eq!((times.lower_bound(5), times.upper_bound(5)), (0, 1));
}

#[test]
fn closest_picks_the_closest_time() {
    // verifies REQ_MEM_BLOCKS_SAME
    let mut times = Blocks::new(1);
    assert!(times.closest(1).is_none());
    for i in 0..10 {
        // 1 ms apart
        times.push([i * 1_000_000]);
    }
    assert_eq!(times.closest(2_400_000), Some(2));
    assert_eq!(times.closest(2_500_000), Some(2));
    assert_eq!(times.closest(2_600_000), Some(3));
    assert_eq!(times.closest(1_000_000_000), Some(9));
}
