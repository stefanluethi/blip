//! The reads of a store as the readers of `blip-kit` take them: of a wrong answer of
//! the store of an application, what fits, so that no view fails on it. Every reader
//! reads buckets, raw samples and runs through these, never through the trait.

#[cfg(any(feature = "widgets", feature = "mcp"))]
use super::Rows;
use super::{Every, M4, Runs, Store};

/// The buckets of [`Store::m4`], `None` unless they have `lanes` lanes. Of lists of
/// other lengths, the buckets that each list has an entry for; of starts that go back,
/// the buckets whose start follows the one kept before.
pub(crate) fn m4(
    store: &dyn Store,
    path: &str,
    range: (u64, u64),
    every: Every,
    lanes: usize,
) -> Option<M4> {
    fitting(store.m4(path, range, every)?, lanes)
}

/// What fits of `m4` with `lanes` lanes, see [`m4`].
fn fitting(m4: M4, lanes: usize) -> Option<M4> {
    if m4.lanes != lanes {
        return None;
    }
    let entries = [&m4.first, &m4.min, &m4.max, &m4.last].map(Vec::len);
    let entries = entries.into_iter().chain([m4.count.len(), m4.gaps.len()]);
    let whole = m4.starts.len() * lanes;
    if entries.clone().all(|len| len == whole) && m4.starts.is_sorted_by(|a, b| a < b) {
        return Some(m4);
    }
    // a bucket of no lanes has all its entries
    let buckets = (entries.min().unwrap_or(0).checked_div(lanes)).unwrap_or(usize::MAX);
    let mut kept: Vec<usize> = Vec::new();
    for (bucket, &start) in m4.starts.iter().enumerate().take(buckets) {
        if kept.last().is_none_or(|&last| m4.starts[last] < start) {
            kept.push(bucket);
        }
    }
    Some(M4 {
        starts: kept.iter().map(|&bucket| m4.starts[bucket]).collect(),
        lanes,
        first: of_buckets(&m4.first, &kept, lanes),
        min: of_buckets(&m4.min, &kept, lanes),
        max: of_buckets(&m4.max, &kept, lanes),
        last: of_buckets(&m4.last, &kept, lanes),
        count: of_buckets(&m4.count, &kept, lanes),
        gaps: of_buckets(&m4.gaps, &kept, lanes),
    })
}

/// The entries of the buckets `kept` in `list`, `lanes` per bucket.
fn of_buckets<T: Copy>(list: &[T], kept: &[usize], lanes: usize) -> Vec<T> {
    (kept.iter())
        .flat_map(|&bucket| &list[bucket * lanes..(bucket + 1) * lanes])
        .copied()
        .collect()
}

/// The samples of [`Store::raw`], without those whose time goes back.
#[cfg(any(feature = "widgets", feature = "mcp"))]
pub(crate) fn raw(store: &dyn Store, path: &str, range: (u64, u64), limit: usize) -> Option<Rows> {
    let mut rows = store.raw(path, range, limit)?;
    in_order(&mut rows.samples, |sample| sample.time);
    Some(rows)
}

/// The runs of [`Store::runs`], without those whose start goes back.
pub(crate) fn runs(
    store: &dyn Store,
    path: &str,
    range: (u64, u64),
    min_width: u64,
    limit: usize,
) -> Option<Runs> {
    let mut runs = store.runs(path, range, min_width, limit)?;
    in_order(&mut runs.runs, |run| run.start);
    Some(runs)
}

/// Hands the numbers of [`Store::scan`] to `visit`, without those whose time goes back
/// and those of a part that has no time or no value for them.
pub(crate) fn scan(
    store: &dyn Store,
    path: &str,
    range: (u64, u64),
    visit: &mut dyn FnMut(&[u64], &[f64]),
) -> bool {
    let mut last = 0;
    store.scan(path, range, &mut |times, values| {
        part(&mut last, times, values, visit)
    })
}

/// Hands what fits of a part of a pass to `visit`: as many times as values, from
/// `last` on and in order, with `last` the time of the last one handed.
fn part(last: &mut u64, times: &[u64], values: &[f64], visit: &mut dyn FnMut(&[u64], &[f64])) {
    let fast = times.len() == values.len()
        && times.first().is_none_or(|first| first >= last)
        && times.is_sorted();
    if fast {
        *last = times.last().copied().unwrap_or(*last);
        return visit(times, values);
    }
    let (mut kept, mut numbers) = (Vec::new(), Vec::new());
    for (&time, &value) in times.iter().zip(values) {
        if time >= *last {
            *last = time;
            kept.push(time);
            numbers.push(value);
        }
    }
    visit(&kept, &numbers);
}

/// Leaves out the items whose `time` is before that of the item kept before.
fn in_order<T>(items: &mut Vec<T>, time: impl Fn(&T) -> u64) {
    let mut last = 0;
    items.retain(|item| {
        let kept = time(item) >= last;
        last = last.max(time(item));
        kept
    });
}

#[cfg(test)]
mod tests;
