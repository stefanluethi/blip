//! The store as the widgets read it: the [`Store`] trait, the [`Trace`] it describes
//! and the reads of its samples.

mod answer;
pub(crate) mod checked;
pub(crate) mod engine;
#[cfg(any(feature = "widgets", feature = "mcp"))]
pub(crate) mod reduce;
mod select;

#[cfg(any(feature = "widgets", feature = "mcp"))]
pub(crate) use answer::Counts;
pub use answer::{Datum, M4, Rows, Run, Runs, Sample};
#[cfg(any(feature = "widgets", feature = "mcp"))]
pub(crate) use select::Bins;
pub use select::{Every, Pick};

use super::actions::Actions;
use super::logs::Logs;
use super::numbers::{Labels, NumberKind};
use super::time_base::TimeBase;
use super::{Activity, Version};

/// What a trace is, without its samples: what views can show of it and what its
/// values are written as, see [`Store::trace`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trace<'a> {
    /// The path of the trace; for an element of an array trace, that of the array.
    pub path: &'a str,
    /// For a field of a record, the index of the `.` in `path` before the first field
    /// name, e.g. 3 for `imu.acc.z`.
    pub fields_start: Option<usize>,
    pub kind: TraceKind<'a>,
    /// How many samples the store holds, the nulls included.
    pub samples: usize,
    /// The lowest and highest finite value of all samples, of all elements of an array
    /// trace or of the one element asked for, `None` without one.
    pub range: Option<(f64, f64)>,
}

/// What the samples of a [`Trace`] are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraceKind<'a> {
    /// Declared by metadata, without samples yet.
    Declared,
    /// Only nulls so far, so the kind is not known yet.
    Nulls,
    /// Numbers or bools, also an element of an array trace; float while all the
    /// values of an element were null.
    Numbers(NumberKind),
    Strings,
    /// Arrays of numbers or bools of the same `shape` in every sample, `kind` `None`
    /// while all their elements were null.
    Arrays {
        shape: &'a [usize],
        kind: Option<NumberKind>,
    },
}

impl TraceKind<'_> {
    /// The type of the samples as the user reads it, e.g. `float` or `int[2×3]`.
    pub fn label(&self) -> String {
        let name = |kind: Option<NumberKind>| kind.map_or("null", NumberKind::name);
        match self {
            Self::Declared | Self::Nulls => "null".to_owned(),
            Self::Numbers(kind) => kind.name().to_owned(),
            Self::Strings => "string".to_owned(),
            Self::Arrays { shape, kind } => {
                let dimensions: Vec<String> = shape.iter().map(usize::to_string).collect();
                format!("{}[{}]", name(*kind), dimensions.join("×"))
            }
        }
    }
}

/// The memory a store takes for its samples and log records, see [`Store::memory`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Memory {
    /// Bytes on the heap now.
    pub used: u64,
    /// Bytes the store keeps itself under, dropping its oldest data when it would take
    /// more.
    pub limit: u64,
    /// The time in nanoseconds before which the store dropped its data, `None` while it
    /// dropped none.
    pub dropped_before: Option<u64>,
}

/// A store of what the targets sent, as the widgets read it. The in-memory store,
/// [`MemoryStore`](super::MemoryStore), is one; another may keep the data elsewhere,
/// e.g. in a database, and load what the widgets ask for.
///
/// The widgets ask each frame, so no call may block. A store that has to load what is
/// asked for answers with what it has, says so in [`Store::pending`], loads the rest
/// on its own (it takes `&self`, so it notes what was asked for behind a `Cell` or a
/// lock) and asks for a repaint when it arrived.
///
/// The samples are read through [`Store::at`], [`Store::raw`], [`Store::runs`],
/// [`Store::m4`] and [`Store::scan`], whose answers are owned and as small as asked
/// for; a store keeps its samples as it likes. The log records are
/// lent as [`Logs`].
pub trait Store {
    /// Changes whenever a trace, the first log record of a path or a list of actions
    /// arrives, or a trace is declared by metadata or its declaration removed, so
    /// widgets list the paths again only then.
    fn paths_version(&self) -> Version;

    /// Changes whenever a sample or a log record arrives, or more of what was asked
    /// for was loaded.
    fn samples_version(&self) -> Version;

    /// Whether the store is loading anything a widget asked for.
    fn pending(&self) -> bool {
        false
    }

    /// The timestamp the times of the widgets count from, of the first sample or log
    /// record.
    fn origin(&self) -> Option<u64>;

    /// What the timestamps count from, `None` while there is no data to tell.
    fn time_base(&self) -> Option<TimeBase>;

    /// The timestamps of the first and the newest sample or log record.
    fn time_span(&self) -> Option<(u64, u64)>;

    /// What arrived in each of `bins` bins of `step` nanoseconds from `start`
    /// nanoseconds on, for the timeline.
    fn activity(&self, start: u64, step: u64, bins: usize) -> Vec<Activity>;

    /// All traces, sorted by path so the fields of a record follow each other. Also the
    /// traces a target declared by metadata that have no samples yet, as
    /// [`TraceKind::Declared`]; a store that leaves them out lists no declared traces.
    fn all_traces(&self) -> Box<dyn Iterator<Item = Trace<'_>> + '_>;

    /// Changes whenever the kind of a trace changes, e.g. with its first value, which
    /// changes what views can show of it.
    fn kinds(&self) -> u64;

    /// The trace at `path`, also a declared one without samples, as
    /// [`Self::all_traces`] lists it, or the element of an array trace at the path of
    /// the element, e.g. `imu.acc[0]`.
    fn trace(&self, path: &str) -> Option<Trace<'_>>;

    /// The sample at `time` nanoseconds as `pick` says, as it is, also a null; `None`
    /// for a path the store does not hold and while there is no such sample.
    fn at(&self, path: &str, time: u64, pick: Pick) -> Option<Sample>;

    /// The samples in `range` (ns, both ends included) as they are, at most `limit`, see
    /// [`Rows`]; `None` for a path the store does not hold.
    fn raw(&self, path: &str, range: (u64, u64), limit: usize) -> Option<Rows>;

    /// The runs of equal values in `range`, at most `limit`, see [`Runs`]. Neighbouring
    /// runs narrower than `min_width` nanoseconds merge into one without a value; a run
    /// of nulls is a gap and merges with none. A value from before the range that changes
    /// at its first time is left out. `None` for a path the store does not hold.
    fn runs(&self, path: &str, range: (u64, u64), min_width: u64, limit: usize) -> Option<Runs>;

    /// Every bucket of `range` cut as `every` says, also an empty one, see [`M4`];
    /// `None` for a path the store does not hold, a range that ends before it starts and
    /// a step of 0.
    fn m4(&self, path: &str, range: (u64, u64), every: Every) -> Option<M4>;

    /// Hands the numbers in `range` of the trace, or the element of an array trace, at
    /// `path` to `visit` in the order of their times, in parts of as many times as
    /// values, a null as NaN. False, without a call, for a path the store does not hold,
    /// a whole array trace and a trace of texts or nulls.
    fn scan(&self, path: &str, range: (u64, u64), visit: &mut dyn FnMut(&[u64], &[f64])) -> bool;

    /// The paths of the fields of the record at `path`, also of nested records.
    fn field_paths<'a>(&'a self, path: &str) -> Box<dyn Iterator<Item = &'a str> + 'a>;

    /// The metadata the target declared for the trace at `path`.
    fn metadata(&self, path: &str) -> Option<&proto::TraceMetadata>;

    /// The unit of the trace at `path`, of an array for its elements.
    fn unit(&self, path: &str) -> Option<&str>;

    /// The description of the trace at `path`, of an array for its elements.
    fn description(&self, path: &str) -> Option<&str>;

    /// The labels of the values of the trace at `path`, of an array for its elements.
    fn labels(&self, path: &str) -> Option<&Labels>;

    /// The range the values of the trace at `path` are expected in, of an array for
    /// its elements.
    fn expected(&self, path: &str) -> Option<(f64, f64)>;

    /// The log records in `range` (ns, both ends included), all of them with `None`,
    /// by path.
    fn logs(&self, range: Option<(u64, u64)>) -> &Logs;

    /// The actions the targets announced.
    fn announced_actions(&self) -> &Actions;

    /// The latest sample of the trace at `readback` with what the trace is, if an
    /// announced action has it as its readback. It is there also while the samples are
    /// not kept.
    fn readback(&self, readback: &str) -> Option<(Trace<'_>, Sample)>;

    /// How many values were received at the path holding the readback trace at
    /// `readback`, 0 if there is none. It only grows.
    fn readback_samples(&self, readback: Option<&str>) -> usize;

    /// The memory the store takes for its samples and log records against its limit,
    /// `None` for a store that does not count it.
    fn memory(&self) -> Option<Memory> {
        None
    }
}
