//! A vector that grows without stopping to copy all its items at once.

use std::ops::Deref;

/// Vectors of this many items or more grow by [`Growing`] copying, smaller ones as
/// usual, which copies so few at once that it takes no time.
const MIN_CAPACITY: usize = 1 << 16;
/// Items copied to the larger buffer for each item pushed, which starts when the
/// smaller one has room for an eighth of its items left, so it is full when all are
/// copied, and the larger buffer is kept beside it only for the last eighth.
const COPIED_PER_ITEM: usize = 8;

/// A vector of `Copy` items, e.g. the samples of a trace, that grows without pausing:
/// a plain vector doubles its buffer when it is full and copies all items at once,
/// about 35 ms for 8 million timestamps. Once this one is seven eighths full, it makes
/// the buffer twice as large and copies eight items over with each item pushed, so the
/// larger buffer holds all items by the time the smaller one is full. It reads as a
/// slice, of the smaller buffer while copying.
#[derive(Clone, Debug)]
pub struct Growing<T> {
    items: Vec<T>,
    /// How many items at the front of `items` were dropped, they are freed with the
    /// buffer.
    start: usize,
    /// The larger buffer while the items are copied to it.
    next: Option<Next<T>>,
    /// Up to how many items can be pushed as to a plain vector, without copying or
    /// starting to.
    room: usize,
}

/// The buffer that the items of a [`Growing`] are copied to. Indices are those of the
/// items of the buffer copied from.
#[derive(Clone, Debug)]
struct Next<T> {
    /// The items from `from` up to `copied`.
    items: Vec<T>,
    /// The first item copied: the dropped ones before it are not.
    from: usize,
    copied: usize,
}

/// What the store counts of buffers against its memory limit, in bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Count {
    /// How many rows can be appended before a buffer reaches a fill point: it allocates,
    /// starts to copy or switches.
    pub rows: usize,
    /// On the heap now.
    pub heap: u64,
    /// What the buffers keep for their next copy, which bounds the heap until the next
    /// fill point.
    pub committed: u64,
    /// `committed` once the buffers due at the next row passed their fill point.
    pub next: u64,
    /// `committed` after the buffers are compacted.
    pub compacted: u64,
}

impl Count {
    /// No buffer: nothing counted, no row to wait for.
    pub const NONE: Count = Count {
        rows: usize::MAX,
        heap: 0,
        committed: 0,
        next: 0,
        compacted: 0,
    };

    /// The most the buffers keep until they are counted again: before or after the
    /// fill point that is due.
    pub fn peak(self) -> u64 {
        self.committed.max(self.next)
    }

    /// The count of both: the fewer rows, the sum of the bytes.
    pub fn plus(self, other: Count) -> Count {
        Count {
            rows: self.rows.min(other.rows),
            heap: self.heap + other.heap,
            committed: self.committed + other.committed,
            next: self.next + other.next,
            compacted: self.compacted + other.compacted,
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

/// The capacity of a new buffer for `kept` items out of a buffer of `capacity`: twice
/// as many, but a buffer that keeps a little more than half compacts into its own size,
/// so that tables a few rows apart from a cut do not each ask for another one.
fn grown(kept: usize, capacity: usize) -> usize {
    if 8 * kept <= 5 * capacity {
        (2 * kept).min(capacity)
    } else {
        2 * kept
    }
}

/// The items that a buffer of `capacity` with `start` dropped items keeps room for,
/// copying to one of `copy` items if it does.
fn committed(capacity: usize, start: usize, copy: Option<usize>) -> usize {
    match copy {
        Some(copy) => (capacity + copy).max(2 * copy),
        None if capacity < MIN_CAPACITY => capacity,
        None => capacity + capacity.min(grown(capacity.saturating_sub(start), capacity)),
    }
}

impl<T> Default for Growing<T> {
    fn default() -> Self {
        Vec::new().into()
    }
}

impl<T: PartialEq> PartialEq for Growing<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T> Deref for Growing<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.items[self.start..]
    }
}

impl<T> From<Vec<T>> for Growing<T> {
    fn from(items: Vec<T>) -> Self {
        Self {
            items,
            start: 0,
            next: None,
            room: 0,
        }
    }
}

impl<T> FromIterator<T> for Growing<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Vec::from_iter(items).into()
    }
}

/// Frees `items`, a large buffer apart from the frame on native platforms, where
/// returning it to the system takes as long as copying it, or right away if no thread
/// can be made for it.
fn release<T: Send + 'static>(items: Vec<T>) {
    #[cfg(not(target_arch = "wasm32"))]
    if items.capacity() >= MIN_CAPACITY {
        // if the thread cannot be made, the closure and the items are dropped here
        let _ = std::thread::Builder::new()
            .name("blip free".to_owned())
            .spawn(move || drop(items));
        return;
    }
    drop(items);
}

impl<T: Copy + Send + 'static> Growing<T> {
    pub fn push(&mut self, item: T) {
        if self.items.len() >= self.room {
            self.make_room(1);
        }
        self.items.push(item);
    }

    /// Appends `count` copies of `item`.
    pub fn extend_repeat(&mut self, item: T, count: usize) {
        if self.items.len() + count > self.room {
            self.make_room(count);
        }
        self.items.extend(std::iter::repeat_n(item, count));
    }

    /// Rotates the items from `start` on right by `by`, e.g. to move the last item to
    /// `start`.
    pub fn rotate_tail(&mut self, start: usize, by: usize) {
        let start = self.start + start;
        self.items[start..].rotate_right(by);
        if let Some(next) = &mut self.next {
            // the moved items are copied again
            next.copied = next.copied.min(start);
            next.items.truncate(next.copied - next.from);
        }
    }

    /// Drops the first `count` items, whose memory is freed when the items are copied
    /// to a new buffer.
    pub(crate) fn drop_front(&mut self, count: usize) {
        self.start += count;
    }

    /// Moves the items to a buffer just large enough for them, and stops copying to a
    /// larger one, e.g. to free the dropped items now.
    pub(crate) fn compact(&mut self) {
        self.next = None;
        self.room = 0;
        let capacity = (2 * (self.items.len() - self.start)).max(4);
        if capacity < self.items.capacity() {
            self.replace(Vec::with_capacity(capacity));
        }
    }

    /// Moves the items that are not dropped to the empty `items`.
    fn replace(&mut self, mut items: Vec<T>) {
        items.extend_from_slice(&self.items[self.start..]);
        release(std::mem::replace(&mut self.items, items));
        self.start = 0;
    }

    /// What the buffers count with `dropped` more items dropped and `per_row` items
    /// appended for each row.
    pub(crate) fn count(&self, per_row: usize, dropped: usize) -> Count {
        let size = size_of::<T>() as u64;
        let (capacity, len) = (self.items.capacity(), self.items.len());
        let start = self.start + dropped;
        let kept = len.saturating_sub(start);
        let copy = self.next.as_ref().map(|next| next.items.capacity());
        let large = capacity >= MIN_CAPACITY;
        let fill = match (copy, large) {
            (None, true) => capacity - capacity / 8,
            _ => capacity,
        };
        let rows = (fill.saturating_sub(len)).checked_div(per_row);
        let committed_now = committed(capacity, start, copy);
        let next = match (rows, &self.next) {
            (Some(1..), _) | (None, _) => committed_now,
            // the copy is done and the larger buffer takes its place
            (Some(0), Some(next)) => {
                committed(copy.unwrap_or(0), start.saturating_sub(next.from), None)
            }
            (Some(0), None) if large => {
                let copy = grown(capacity.saturating_sub(start), capacity);
                committed(capacity, start, Some(copy))
            }
            (Some(0), None) => {
                let new = if start == 0 {
                    (2 * capacity).max(len + per_row)
                } else {
                    grown(kept, capacity).max(kept + per_row)
                };
                committed(new.max(4), 0, None)
            }
        };
        let compact = (2 * kept).max(4).min(capacity);
        Count {
            rows: rows.unwrap_or(usize::MAX),
            heap: (capacity + copy.unwrap_or(0)) as u64 * size,
            committed: committed_now as u64 * size,
            next: next as u64 * size,
            compacted: (if compact >= MIN_CAPACITY {
                2 * compact
            } else {
                compact
            }) as u64
                * size,
        }
    }

    /// Copies on to the larger buffer for `additional` items to be pushed, switches to
    /// it when the smaller one has no room for them, and starts copying once seven
    /// eighths full.
    fn make_room(&mut self, additional: usize) {
        if let Some(next) = &mut self.next {
            let end = (next.copied + COPIED_PER_ITEM * additional).min(self.items.len());
            next.items.extend_from_slice(&self.items[next.copied..end]);
            next.copied = end;
        }
        if self.items.len() + additional > self.items.capacity()
            && let Some(Next {
                mut items,
                from,
                copied,
            }) = self.next.take()
        {
            // none or a few left to copy, unless many items are pushed at once
            items.extend_from_slice(&self.items[copied..]);
            release(std::mem::replace(&mut self.items, items));
            // the items dropped while copying are dead in the new buffer
            self.start -= from;
        }
        if self.items.len() + additional > self.items.capacity() {
            if self.start == 0 {
                // as usual for small vectors, or more items than double the capacity
                self.items.reserve(additional);
            } else {
                let kept = self.items.len() - self.start;
                let capacity = grown(kept, self.items.capacity()).max(kept + additional);
                self.replace(Vec::with_capacity(capacity.max(4)));
            }
        }
        let capacity = self.items.capacity();
        let filled = self.items.len() + additional;
        if self.next.is_none() && capacity >= MIN_CAPACITY && filled > capacity - capacity / 8 {
            let items = Vec::with_capacity(grown(capacity - self.start, capacity));
            self.next = Some(Next {
                items,
                from: self.start,
                copied: self.start,
            });
        }
        self.room = match (&self.next, capacity < MIN_CAPACITY) {
            // each item pushed copies some
            (Some(_), _) => 0,
            (None, true) => capacity,
            (None, false) => capacity - capacity / 8,
        };
    }
}

#[cfg(test)]
mod tests;
