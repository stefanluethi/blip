//! A t-digest: the quantiles of many values estimated from some thousand centroids,
//! without a sort of all values (the merging digest of Dunning and Ertl). A column
//! keeps one per chunk of rows, which a query merges with the rows at its edges.

use super::blocks::Count;
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// How finely the digest of a query cuts the values, δ of the paper. A centroid spans at
/// most π/δ in rank at the median and less towards the ends (the arcsine scale k1).
pub(crate) const DELTA: f64 = 2_000.0;
/// How finely the digest of a chunk cuts its values. An estimate is off by at most half
/// a centroid of the chunks and half one of the query: π/1 000 + π/4 000 ≈ 0.0039 in
/// rank, within 0.5 %.
pub(crate) const CHUNK_DELTA: f64 = 500.0;
/// The rows of a column with a digest of their own, a multiple of the rows of a block.
pub(crate) const CHUNK: usize = 16_384;
/// The values or merged centroids taken in before they are merged into the centroids.
const BUFFER: usize = 16_000;
/// The bytes of the centroids of a chunk's digest at most: two centroids side by side
/// span more than a step of the scale, which spans δ/2 steps, so there are at most δ + 1.
const CHUNK_BYTES: u64 = (CHUNK_DELTA as u64 + 1) * size_of::<Centroid>() as u64;

/// Values near each other, by their mean and their number.
#[derive(Clone, Copy, Debug)]
struct Centroid {
    mean: f64,
    weight: f64,
}

/// The centroids of finite values in ascending order of their means, and the exact
/// lowest and highest value.
#[derive(Clone, Debug)]
pub(crate) struct Digest {
    delta: f64,
    centroids: Vec<Centroid>,
    /// The keys of the values taken in since, see [`order`].
    buffer: Vec<i64>,
    /// The centroids of the digests merged since.
    merged: Vec<Centroid>,
    /// The values in the centroids.
    count: f64,
    min: f64,
    max: f64,
}

impl Digest {
    /// The digest, cut by `delta`, of the `digests` and the finite `values`.
    pub(crate) fn of<'a>(
        delta: f64,
        digests: impl IntoIterator<Item = &'a Digest>,
        values: impl Iterator<Item = f64>,
    ) -> Self {
        let mut digest = Digest {
            delta,
            centroids: Vec::new(),
            buffer: Vec::new(),
            merged: Vec::new(),
            count: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        };
        digests.into_iter().for_each(|other| digest.merge(other));
        values.for_each(|value| digest.add(value));
        digest.compress();
        // a digest kept for a chunk holds its centroids only
        (digest.buffer, digest.merged) = (Vec::new(), Vec::new());
        digest.centroids.shrink_to_fit();
        digest
    }

    fn add(&mut self, value: f64) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.buffer.push(order(value.to_bits() as i64));
        if self.buffer.len() == BUFFER {
            self.compress();
        }
    }

    /// Takes in the centroids of `other`, a digest made by [`Digest::of`].
    fn merge(&mut self, other: &Digest) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
        self.merged.extend_from_slice(&other.centroids);
        if self.merged.len() >= BUFFER {
            self.compress();
        }
    }

    /// Merges the buffered values and centroids into the centroids, each centroid as
    /// large as the scale lets it be where it starts.
    fn compress(&mut self) {
        if self.buffer.is_empty() && self.merged.is_empty() {
            return;
        }
        // integers sort faster than floats
        self.buffer.sort_unstable();
        (self.merged).sort_unstable_by_key(|centroid| order(centroid.mean.to_bits() as i64));
        let merged: f64 = self.merged.iter().map(|centroid| centroid.weight).sum();
        let total = self.count + self.buffer.len() as f64 + merged;
        let old = std::mem::take(&mut self.centroids).into_iter();
        let buffered = self.buffer.drain(..).map(|key| Centroid {
            mean: f64::from_bits(order(key) as u64),
            weight: 1.0,
        });
        // the old and the new centroids in ascending order of their means
        let items = ascending(ascending(old, buffered), self.merged.drain(..));
        // the centroid under way: its first mean, the sum of the others less it by
        // weight, which keeps it precise far from zero and needs no division, and the
        // weight of all
        let (mut first, mut sum, mut weight) = (0.0, 0.0, 0.0);
        let (mut before, mut limit) = (0.0, 0.0);
        for item in items {
            if before + weight + item.weight <= limit {
                sum += (item.mean - first) * item.weight;
                weight += item.weight;
                continue;
            }
            if weight > 0.0 {
                self.centroids.push(Centroid {
                    mean: first + sum / weight,
                    weight,
                });
                before += weight;
            }
            limit = total * next_limit(before / total, self.delta);
            (first, sum, weight) = (item.mean, 0.0, item.weight);
        }
        self.centroids.push(Centroid {
            mean: first + sum / weight,
            weight,
        });
        self.count = total;
    }

    /// The estimate of the `q` quantile, NaN without values. It is linear between the
    /// centroids as numpy's default (type 7) is between the values, each centroid at the
    /// middle of the ranks of its values and the lowest and highest value at the ends:
    /// of centroids of one value each, it is type 7. Quantiles 0 and 1 are exact.
    pub(crate) fn quantile(&self, q: f64) -> f64 {
        match q {
            _ if self.count == 0.0 => return f64::NAN,
            // a centroid at an end need not hold the lowest or highest value
            ..=0.0 => return self.min,
            1.0.. => return self.max,
            _ => {}
        }
        let rank = q * (self.count - 1.0);
        let mut before = 0.0;
        let mut previous = (0.0, self.min);
        for centroid in &self.centroids {
            let at = before + (centroid.weight - 1.0) / 2.0;
            if rank < at {
                return between(previous, (at, centroid.mean), rank);
            }
            previous = (at, centroid.mean);
            before += centroid.weight;
        }
        between(previous, (self.count - 1.0, self.max), rank)
    }
}

/// The items of `a` and `b`, each in ascending order of their means, in that order.
fn ascending(
    a: impl Iterator<Item = Centroid>,
    b: impl Iterator<Item = Centroid>,
) -> impl Iterator<Item = Centroid> {
    let (mut a, mut b) = (a.peekable(), b.peekable());
    std::iter::from_fn(move || match (a.peek(), b.peek()) {
        (Some(x), Some(y)) if x.mean > y.mean => b.next(),
        (Some(_), _) => a.next(),
        (None, _) => b.next(),
    })
}

/// The key of a float from its bits, or its bits from the key: the key sorts as an
/// integer as the float does, since the bits of a negative float but its sign are
/// flipped, so that it sorts below those nearer zero.
fn order(bits: i64) -> i64 {
    bits ^ ((bits >> 63) as u64 >> 1) as i64
}

/// The highest rank, as a part of all, that a centroid which starts at the rank `q`
/// may reach: one step on the arcsine scale k1 = δ / 2π · asin(2q − 1).
fn next_limit(q: f64, delta: f64) -> f64 {
    let angle = (2.0 * q - 1.0).asin() + 2.0 * std::f64::consts::PI / delta;
    (angle.min(std::f64::consts::FRAC_PI_2).sin() + 1.0) / 2.0
}

/// The value at `rank` on the line from `(at, value)` to `(next_at, next)`.
fn between((at, value): (f64, f64), (next_at, next): (f64, f64), rank: f64) -> f64 {
    match next_at > at {
        true => value + (rank - at) / (next_at - at) * (next - value),
        false => next,
    }
}

/// The digests of the [`CHUNK`]s of a column, a slot per chunk and lane from the chunk
/// of its first row on, each built when a query first asks for it. They are kept only
/// once the memory count holds them: a query asks for them, the next count reserves
/// their memory, and until then a query reads all its rows.
#[derive(Debug, Default)]
pub(crate) struct Chunks {
    /// Whether a query asked for a digest.
    asked: AtomicBool,
    /// The slots, while the digests are kept.
    slots: Option<VecDeque<OnceLock<Digest>>>,
}

impl Chunks {
    /// Asks for the digests to be kept, and tells whether they are.
    pub(crate) fn ask(&self) -> bool {
        self.asked.store(true, Ordering::Relaxed);
        self.slots.is_some()
    }

    /// Keeps the digests from now on, with `slots` for the chunks held, if a query asked.
    pub(crate) fn keep(&mut self, slots: usize) {
        if self.slots.is_none() && *self.asked.get_mut() {
            self.slots = Some(VecDeque::new());
            self.hold(slots);
        }
    }

    /// Adds empty slots, for chunks begun, up to `slots` while the digests are kept.
    pub(crate) fn hold(&mut self, slots: usize) {
        if let Some(held) = &mut self.slots {
            held.resize_with(slots.max(held.len()), OnceLock::new);
        }
    }

    /// The digest of the kept `slot`, built by `build` when first asked for.
    pub(crate) fn get(&self, slot: usize, build: impl FnOnce() -> Digest) -> &Digest {
        let slots = self.slots.as_ref().expect("asked for while kept");
        slots[slot].get_or_init(build)
    }

    /// Drops the digests of the first `dropped` slots and those of `reset`, whose rows
    /// changed, the slots after the drop.
    pub(crate) fn drop_front(&mut self, dropped: usize, reset: Range<usize>) {
        if let Some(slots) = &mut self.slots {
            slots.drain(..dropped.min(slots.len()));
            let reset = reset.start.min(slots.len())..reset.end.min(slots.len());
            slots.range_mut(reset).for_each(|slot| {
                slot.take();
            });
        }
    }

    /// What the digests count while kept: each slot, `kept` of them with a digest's
    /// centroids as they may be built, and `next` more of both once the next row starts
    /// a chunk, the slots held twice while a full deque moves.
    pub(crate) fn count(&self, kept: usize, next: usize) -> Count {
        let Some(slots) = &self.slots else {
            return Count::NONE;
        };
        let slot = size_of::<OnceLock<Digest>>() as u64;
        let heap = slots.capacity() as u64 * slot + kept as u64 * CHUNK_BYTES;
        let grown = match slots.len() + next > slots.capacity() {
            true => (slots.len() + next).max(2 * slots.capacity()) as u64 * slot,
            false => 0,
        };
        Count {
            rows: usize::MAX,
            heap,
            next: heap + next as u64 * CHUNK_BYTES + grown,
        }
    }

    /// Whether the digest of each slot is built, `None` while they are not kept.
    #[cfg(test)]
    pub(crate) fn built(&self) -> Option<Vec<bool>> {
        let slots = self.slots.as_ref()?;
        Some(slots.iter().map(|slot| slot.get().is_some()).collect())
    }
}

impl Clone for Chunks {
    fn clone(&self) -> Self {
        Chunks {
            asked: AtomicBool::new(self.asked.load(Ordering::Relaxed)),
            slots: self.slots.clone(),
        }
    }
}

/// A cache of the rows: equal columns are equal whatever digests they built.
impl PartialEq for Chunks {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The `q` quantile of the `sorted` values as numpy's default (type 7), the exact one
/// the tests compare the estimate with.
#[cfg(test)]
pub(crate) fn exact(sorted: &[f64], q: f64) -> f64 {
    let at = (sorted.len() - 1) as f64 * q;
    let below = at.floor() as usize;
    let fraction = at - below as f64;
    match sorted.get(below + 1) {
        Some(&next) if fraction > 0.0 => sorted[below] + fraction * (next - sorted[below]),
        _ => sorted[below],
    }
}
