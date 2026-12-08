use super::*;

#[test]
fn items_are_kept_in_order_while_growing() {
    let mut growing = Growing::default();
    let mut plain = vec![];
    for item in 0..(MIN_CAPACITY * 9) as u64 {
        match item % 1000 {
            0 => {
                growing.extend_repeat(item, 3);
                plain.extend([item; 3]);
            }
            _ => {
                growing.push(item);
                plain.push(item);
            }
        }
        if item % 7919 == 0 {
            // a late item moved into place, also into what was copied already
            let start = plain.len() / 3;
            growing.rotate_tail(start, 1);
            plain[start..].rotate_right(1);
        }
        assert_eq!(growing.len(), plain.len());
    }
    assert_eq!(&*growing, plain.as_slice());
}

#[test]
fn the_larger_buffer_is_filled_before_switching() {
    let mut growing = Growing::from(Vec::with_capacity(MIN_CAPACITY));
    for item in 0..MIN_CAPACITY as u32 {
        growing.push(item);
    }
    // the copying started seven eighths full and is all but done when full
    let Next { items, copied, .. } = growing.next.as_ref().unwrap();
    assert!(*copied + COPIED_PER_ITEM >= MIN_CAPACITY, "{copied}");
    assert_eq!(items.len(), *copied);
    growing.push(0);
    assert!(growing.items.capacity() >= 2 * MIN_CAPACITY);
    assert_eq!(growing.len(), MIN_CAPACITY + 1);
    // and starts again only seven eighths full
    assert!(growing.next.is_none());
}

/// A buffer of `capacity` items holding `0..len`.
fn filled(capacity: usize, len: u64) -> Growing<u64> {
    let mut growing = Growing::from(Vec::with_capacity(capacity));
    (0..len).for_each(|item| growing.push(item));
    growing
}

#[test]
fn a_dropped_front_is_compacted_on_the_copy() {
    let mut growing = filled(MIN_CAPACITY, 40000);
    growing.drop_front(20000);
    let count = growing.count(1, 0);
    assert_eq!(
        (
            count.rows,
            count.heap,
            count.committed,
            count.next,
            count.compacted
        ),
        (17344, 524_288, 1_048_576, 1_048_576, 320_000)
    );
    assert_eq!(growing.count(1, 15000).committed, 1_012_864);
    (40000..57344).for_each(|item| growing.push(item));
    let count = growing.count(1, 0);
    assert_eq!((count.rows, count.next), (0, 1_457_152));
    growing.push(57344);
    let count = growing.count(1, 0);
    assert_eq!((count.heap, count.committed), (1_252_864, 1_457_152));
    (57345..=65536).for_each(|item| growing.push(item));
    let count = growing.count(1, 0);
    assert_eq!(growing.items.capacity(), 91_072);
    assert_eq!(
        (growing.len(), growing[0], growing[45536]),
        (45_537, 20000, 65536)
    );
    assert_eq!((count.heap, count.committed), (728_576, 1_457_152));
    assert!(growing.iter().copied().eq(20000..65537));
}

#[test]
fn a_front_dropped_while_copying_stays_dropped() {
    let mut growing = filled(MIN_CAPACITY, 40000);
    growing.drop_front(20000);
    (40000..57345).for_each(|item| growing.push(item));
    growing.drop_front(5000);
    (57345..=65536).for_each(|item| growing.push(item));
    let count = growing.count(1, 0);
    assert_eq!((growing[0], growing.len()), (25000, 40_537));
    assert_eq!((count.heap, count.committed), (728_576, 1_457_152));
}

#[test]
fn a_buffer_keeping_little_more_than_half_copies_into_its_own_size() {
    let mut growing = filled(MIN_CAPACITY, 40000);
    growing.drop_front(30000);
    assert_eq!(growing.count(1, 0).committed, 1_048_576);
    (40000..57345).for_each(|item| growing.push(item));
    assert_eq!(growing.next.as_ref().unwrap().items.capacity(), 65_536);
    assert_eq!(growing.count(1, 0).heap, 1_048_576);
}

#[test]
fn a_small_buffer_shrinks_to_its_kept_items_when_full() {
    let mut growing = filled(64, 64);
    growing.drop_front(48);
    let count = growing.count(1, 0);
    assert_eq!(
        (
            count.rows,
            count.heap,
            count.committed,
            count.next,
            count.compacted
        ),
        (0, 512, 512, 256, 256)
    );
    growing.push(64);
    assert_eq!(growing.items.capacity(), 32);
    assert!(growing.iter().copied().eq(48..=64));
}

#[test]
fn compact_keeps_the_items_in_a_smaller_buffer() {
    let mut growing = filled(MIN_CAPACITY, 40000);
    growing.drop_front(20000);
    growing.compact();
    assert_eq!(growing.items.capacity(), 40_000);
    assert!(growing.iter().copied().eq(20000..40000));
    assert_eq!(growing.count(1, 0).heap, 320_000);
}

#[test]
fn rows_count_whole_rows_to_the_fill_point() {
    let growing = filled(64, 10);
    assert_eq!(growing.count(3, 0).rows, 18);
    assert_eq!(growing.count(0, 0).rows, usize::MAX);
}
