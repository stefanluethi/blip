//! A column of `Copy` items in blocks of a fixed size, which grows without copying
//! and frees whole blocks at its front.

use std::collections::VecDeque;
use std::ops::{Index, Range};

/// The bytes of a block, a size the allocator reuses as blocks are freed and taken.
const BLOCK_BYTES: usize = 4096;

/// What the store counts of blocks and buffers against its memory limit, in bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Count {
    /// How many rows can be appended before a column takes a new block.
    pub rows: usize,
    /// On the heap: whole blocks, the slots of their deques, texts and log buffers.
    pub heap: u64,
    /// `heap` once the next row took its new blocks, with the slots of a full deque
    /// while they move to a larger one.
    pub next: u64,
}

impl Count {
    /// No buffer: nothing counted, no row to wait for.
    pub const NONE: Count = Count {
        rows: usize::MAX,
        heap: 0,
        next: 0,
    };

    /// The count of both: the fewer rows, the sum of the bytes.
    pub fn plus(self, other: Count) -> Count {
        Count {
            rows: self.rows.min(other.rows),
            heap: self.heap + other.heap,
            next: self.next + other.next,
        }
    }
}

/// The share of `bytes` that `kept` of `len` items hold, e.g. of the texts of samples.
pub(crate) fn share(bytes: u64, kept: usize, len: usize) -> u64 {
    if len == 0 {
        return 0;
    }
    (bytes as u128 * kept as u128 / len as u128) as u64
}

/// What the blocks of a test's thread allocated, freed and held at most, to check that
/// a column grows by whole blocks and no block by copying.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Record {
    pub allocated: usize,
    pub freed: usize,
    /// The bytes of the largest block after a row went in.
    pub largest: usize,
}

#[cfg(test)]
thread_local! {
    static RECORD: std::cell::Cell<Record> = const { std::cell::Cell::new(Record {
        allocated: 0,
        freed: 0,
        largest: 0,
    }) };
}

/// The record of this thread since the last call, which starts a new one.
#[cfg(test)]
pub(crate) fn take_record() -> Record {
    RECORD.take()
}

#[cfg(test)]
fn record(change: impl FnOnce(&mut Record)) {
    let mut record = RECORD.get();
    change(&mut record);
    RECORD.set(record);
}

/// The items of a column in rows of `lanes` items each, e.g. the elements of an array,
/// in blocks of 4 KiB that hold a power of two of rows. A new row goes into the last
/// block or a new one, a drop frees the blocks it empties at the front, so no row is
/// ever copied into a larger buffer.
#[derive(Clone, Debug)]
pub(crate) struct Blocks<T> {
    /// Full but the last, each allocated for `lanes << shift` items.
    blocks: VecDeque<Vec<T>>,
    /// The rows dropped from the first block.
    first: usize,
    len: usize,
    lanes: usize,
    /// The rows of a block are `1 << shift`.
    shift: u32,
}

impl<T> Default for Blocks<T> {
    fn default() -> Self {
        Self::new(1)
    }
}

impl<T: PartialEq> PartialEq for Blocks<T> {
    fn eq(&self, other: &Self) -> bool {
        self.lanes == other.lanes
            && self.len == other.len
            && (0..self.len).all(|row| self.row(row) == other.row(row))
    }
}

impl<T> Index<usize> for Blocks<T> {
    type Output = T;

    /// The first item of `row`, the item of a column of one lane.
    fn index(&self, row: usize) -> &T {
        self.at(row, 0)
    }
}

impl<T> Blocks<T> {
    /// A column of `lanes` items per row: as many rows in a block as fit, at least one,
    /// rounded down to a power of two.
    pub(crate) const fn new(lanes: usize) -> Self {
        let fit = match lanes {
            0 => 1,
            lanes => BLOCK_BYTES / size_of::<T>() / lanes,
        };
        Self {
            blocks: VecDeque::new(),
            first: 0,
            len: 0,
            lanes,
            shift: if fit > 1 { fit.ilog2() } else { 0 },
        }
    }

    /// The number of rows.
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// The rows of a block less one, which keep the place of a row in its block.
    fn mask(&self) -> usize {
        (1 << self.shift) - 1
    }

    /// The first row after the block of `row`.
    fn next_block(&self, row: usize) -> usize {
        ((self.first + row) | self.mask()) + 1 - self.first
    }

    /// The item of `row` in `lane`, read from its block without a slice of the row.
    pub(crate) fn at(&self, row: usize, lane: usize) -> &T {
        debug_assert!(row < self.len && lane < self.lanes);
        let at = self.first + row;
        &self.blocks[at >> self.shift][(at & self.mask()) * self.lanes + lane]
    }

    /// The items of `rows`, which lie in one block; none without lanes.
    pub(crate) fn items(&self, rows: Range<usize>) -> &[T] {
        debug_assert!(rows.end <= self.len);
        let at = self.first + rows.start;
        let start = (at & self.mask()) * self.lanes;
        match self.blocks.get(at >> self.shift) {
            Some(block) => &block[start..start + rows.len() * self.lanes],
            None => &[],
        }
    }

    /// The items of `row`, one per lane.
    pub(crate) fn row(&self, row: usize) -> &[T] {
        self.items(row..row + 1)
    }

    pub(crate) fn row_mut(&mut self, row: usize) -> &mut [T] {
        debug_assert!(row < self.len);
        let at = self.first + row;
        let start = (at & self.mask()) * self.lanes;
        match self.blocks.get_mut(at >> self.shift) {
            Some(block) => &mut block[start..start + self.lanes],
            None => &mut [],
        }
    }

    /// The items of `rows` a block at a time, `lanes` per row: a walk over many rows
    /// reads slices instead of finding the block of each row.
    pub(crate) fn runs(&self, rows: Range<usize>) -> impl Iterator<Item = &[T]> {
        let mut row = rows.start;
        std::iter::from_fn(move || {
            let start = row;
            row = rows.end.min(self.next_block(row));
            (start < rows.end).then(|| self.items(start..row))
        })
    }

    /// The items of `rows` here and in `other` side by side, a run of rows at a time
    /// that lies in one block of each.
    pub(crate) fn beside<'a, U>(
        &'a self,
        other: &'a Blocks<U>,
        rows: Range<usize>,
    ) -> impl Iterator<Item = (&'a [T], &'a [U])> {
        let mut row = rows.start;
        std::iter::from_fn(move || {
            let start = row;
            row = (rows.end.min(self.next_block(row))).min(other.next_block(row));
            (start < rows.end).then(|| (self.items(start..row), other.items(start..row)))
        })
    }

    /// The items of `rows` in `lane`, read a block at a time. Walk them with `fold`,
    /// `for_each` or `position`, which iterate the slices inside.
    pub(crate) fn lane(&self, rows: Range<usize>, lane: usize) -> impl Iterator<Item = &T> {
        let lanes = self.lanes;
        (self.runs(rows)).flat_map(move |items| items[lane..].iter().step_by(lanes))
    }

    /// The first row of `rows` whose item in `lane` is `wanted`, else their end.
    pub(crate) fn find(
        &self,
        rows: Range<usize>,
        lane: usize,
        wanted: impl Fn(&T) -> bool,
    ) -> usize {
        let (start, end) = (rows.start, rows.end);
        let found = self.lane(rows, lane).position(wanted);
        found.map_or(end, |at| start + at)
    }

    /// The first item of `row`, `None` past the last row.
    pub(crate) fn get(&self, row: usize) -> Option<&T> {
        (row < self.len).then(|| &self[row])
    }

    /// Appends a row of the `lanes` items of `row`.
    pub(crate) fn push(&mut self, row: impl IntoIterator<Item = T>) {
        let size = self.lanes << self.shift;
        if size > 0 && self.blocks.back().is_none_or(|last| last.len() == size) {
            self.blocks.push_back(Vec::with_capacity(size));
            #[cfg(test)]
            record(|record| record.allocated += 1);
        }
        if let Some(last) = self.blocks.back_mut() {
            last.extend(row);
            #[cfg(test)]
            let bytes = last.capacity() * size_of::<T>();
            #[cfg(test)]
            record(|record| record.largest = record.largest.max(bytes));
        }
        self.len += 1;
    }

    /// Drops the first `rows` rows and frees the blocks they empty.
    pub(crate) fn drop_front(&mut self, rows: usize) {
        self.len -= rows;
        self.first += rows;
        let emptied = (self.first >> self.shift).min(self.blocks.len());
        self.blocks.drain(..emptied);
        self.first -= emptied << self.shift;
        #[cfg(test)]
        record(|record| record.freed += emptied);
    }

    /// Moves the last row to `at`, after the rows before it, e.g. a sample that arrived
    /// late: each block from the one of `at` on shifts its rows by one and passes its
    /// last on to the next.
    pub(crate) fn rotate_tail(&mut self, at: usize) {
        let Some(mut last) = self.blocks.pop_back() else {
            return;
        };
        let (at, lanes) = (self.first + at, self.lanes);
        let carried = last.len() - lanes;
        let mut from = (at & ((1 << self.shift) - 1)) * lanes;
        for block in self.blocks.range_mut(at >> self.shift..) {
            // the last row of the block goes to `from`, the row carried takes its place
            block[from..].rotate_right(lanes);
            block[from..from + lanes].swap_with_slice(&mut last[carried..]);
            from = 0;
        }
        last[from..].rotate_right(lanes);
        self.blocks.push_back(last);
    }

    /// The column with `map` applied to each item, e.g. floats as integers.
    pub(crate) fn map<U: Copy>(&self, map: impl Fn(T) -> U) -> Blocks<U>
    where
        T: Copy,
    {
        let mut mapped = Blocks::new(self.lanes);
        for row in 0..self.len {
            mapped.push(self.row(row).iter().map(|&item| map(item)));
        }
        mapped
    }

    /// What the blocks count with `dropped` more rows dropped: the blocks kept and the
    /// slots of the deque, and one block more once the next row starts one.
    pub(crate) fn count(&self, dropped: usize) -> Count {
        let size = self.lanes << self.shift;
        let block = (size * size_of::<T>()) as u64;
        let slots = (self.blocks.capacity() * size_of::<Vec<T>>()) as u64;
        let room = self.blocks.back().map_or(0, |last| size - last.len());
        let rows = room.checked_div(self.lanes).unwrap_or(usize::MAX);
        let kept =
            self.blocks.len() - ((self.first + dropped) >> self.shift).min(self.blocks.len());
        let heap = kept as u64 * block + slots;
        let next = match (rows, kept == self.blocks.capacity()) {
            // the deque doubles: its slots are held three times while they move
            (0, true) => heap + block + 2 * slots,
            (0, false) => heap + block,
            _ => heap,
        };
        Count { rows, heap, next }
    }
}

/// Searching timestamps, ascending.
impl Blocks<u64> {
    /// The first row at or after `t`.
    pub(crate) fn lower_bound(&self, t: u64) -> usize {
        self.partition_point(|time| time < t)
    }

    /// The first row after `t`.
    pub(crate) fn upper_bound(&self, t: u64) -> usize {
        self.partition_point(|time| time <= t)
    }

    /// The first row for which `before` is false: by the last item of each block, then
    /// in one block.
    fn partition_point(&self, before: impl Fn(u64) -> bool) -> usize {
        let block = (self.blocks).partition_point(|items| items.last().is_some_and(|&t| before(t)));
        let Some(items) = self.blocks.get(block) else {
            return self.len;
        };
        // the rows dropped from the first block are not searched
        let start = if block == 0 { self.first } else { 0 };
        let row = (block << self.shift) + start + items[start..].partition_point(|&t| before(t));
        row - self.first
    }

    /// The first row at or after `t`, stepping from the row `guess` either way in
    /// doubling steps, so a near guess is found in a few.
    pub(crate) fn gallop(&self, guess: usize, t: u64) -> usize {
        let guess = guess.min(self.len);
        let (mut low, mut high, mut step) = (guess, guess, 1);
        while low > 0 && self[low - 1] >= t {
            high = low - 1;
            low = low.saturating_sub(step);
            step *= 2;
        }
        while high < self.len && self[high] < t {
            low = high + 1;
            high += step;
            step *= 2;
        }
        let mut high = high.min(self.len);
        while low < high {
            let middle = low + (high - low) / 2;
            if self[middle] < t {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    /// The row whose time is closest to `t`, the earlier of two as close.
    pub(crate) fn closest(&self, t: u64) -> Option<usize> {
        let next = self.lower_bound(t);
        [next.checked_sub(1), Some(next)]
            .into_iter()
            .flatten()
            .filter(|&row| row < self.len)
            .min_by_key(|&row| self[row].abs_diff(t))
    }
}

#[cfg(test)]
mod tests;
