//! The widgets read through the [`Store`] trait only: a store that is not the
//! in-memory one feeds a plot, and sees what the plot asks for.

use blip_kit::store::actions::{Actions, Invoker};
use blip_kit::store::logs::Logs;
use blip_kit::store::numbers::Labels;
use blip_kit::store::time_base::TimeBase;
use blip_kit::store::triggers::{Condition, Edge, Trigger};
use blip_kit::store::value::Value;
use blip_kit::store::{
    Activity, Every, Ingest as _, Input, M4, MemoryStore, Pick, Rows, Runs, Sample, Store, Trace,
    Version,
};
use blip_kit::widgets::memory::gauge;
use blip_kit::widgets::time::TimeRange;
use blip_kit::widgets::view::plot::Plot;
use blip_kit::widgets::view::{ViewContext, Viewable};
use std::cell::RefCell;

/// A read as [`Loading`] notes it, with how many buckets, samples, runs or
/// points its answer held.
#[derive(Debug)]
struct Queried {
    path: String,
    range: (u64, u64),
    select: Asked,
    answered: usize,
}

/// The read asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Asked {
    M4(Every),
    Scan,
    At,
    Runs(usize),
    Raw(usize),
}

/// A store that loads: it keeps what it loaded so far in an in-memory store, notes
/// the reads it is asked for and says that more is on its way.
#[derive(Default)]
struct Loading {
    loaded: MemoryStore,
    queried: RefCell<Vec<Queried>>,
    /// Whether it answers wrong, as a store with a mistake: each list of buckets one
    /// entry short, the times of each part of a pass turned back.
    wrong: bool,
    /// The rows that each bucket counts fewer of than its pass hands over, as a store
    /// that took them in between the two reads.
    uncounted: u64,
}

impl Store for Loading {
    fn paths_version(&self) -> Version {
        self.loaded.paths_version()
    }
    fn samples_version(&self) -> Version {
        self.loaded.samples_version()
    }
    fn pending(&self) -> bool {
        true
    }
    fn origin(&self) -> Option<u64> {
        self.loaded.origin()
    }
    fn time_base(&self) -> Option<TimeBase> {
        self.loaded.time_base()
    }
    fn time_span(&self) -> Option<(u64, u64)> {
        self.loaded.time_span()
    }
    fn activity(&self, start: u64, step: u64, bins: usize) -> Vec<Activity> {
        self.loaded.activity(start, step, bins)
    }
    fn all_traces(&self) -> Box<dyn Iterator<Item = Trace<'_>> + '_> {
        self.loaded.all_traces()
    }
    fn kinds(&self) -> u64 {
        self.loaded.kinds()
    }
    fn trace(&self, path: &str) -> Option<Trace<'_>> {
        self.loaded.trace(path)
    }
    fn at(&self, path: &str, time: u64, pick: Pick) -> Option<Sample> {
        let sample = self.loaded.at(path, time, pick);
        self.note(path, (0, u64::MAX), Asked::At, sample.iter().count());
        sample
    }
    fn raw(&self, path: &str, range: (u64, u64), limit: usize) -> Option<Rows> {
        let rows = self.loaded.raw(path, range, limit);
        let answered = rows.as_ref().map_or(0, |rows| rows.samples.len());
        self.note(path, range, Asked::Raw(limit), answered);
        rows
    }
    fn runs(&self, path: &str, range: (u64, u64), min_width: u64, limit: usize) -> Option<Runs> {
        let runs = self.loaded.runs(path, range, min_width, limit);
        let answered = runs.as_ref().map_or(0, |runs| runs.runs.len());
        self.note(path, range, Asked::Runs(limit), answered);
        runs
    }
    fn m4(&self, path: &str, range: (u64, u64), every: Every) -> Option<M4> {
        let mut m4 = self.loaded.m4(path, range, every);
        if let Some(m4) = m4.as_mut().filter(|_| self.wrong) {
            for list in [&mut m4.first, &mut m4.min, &mut m4.max, &mut m4.last] {
                list.pop();
            }
            m4.count.pop();
            m4.gaps.pop();
        }
        for count in m4.iter_mut().flat_map(|m4| &mut m4.count) {
            *count = count.saturating_sub(self.uncounted);
        }
        let answered = m4.as_ref().map_or(0, |m4| m4.starts.len());
        self.note(path, range, Asked::M4(every), answered);
        m4
    }
    fn scan(&self, path: &str, range: (u64, u64), visit: &mut dyn FnMut(&[u64], &[f64])) -> bool {
        let mut answered = 0;
        let held = self.loaded.scan(path, range, &mut |times, values| {
            answered += times.len();
            match self.wrong {
                true => visit(&times.iter().rev().copied().collect::<Vec<_>>(), values),
                false => visit(times, values),
            }
        });
        self.note(path, range, Asked::Scan, answered);
        held
    }
    fn field_paths<'a>(&'a self, path: &str) -> Box<dyn Iterator<Item = &'a str> + 'a> {
        self.loaded.field_paths(path)
    }
    fn metadata(&self, path: &str) -> Option<&proto::TraceMetadata> {
        self.loaded.metadata(path)
    }
    fn unit(&self, path: &str) -> Option<&str> {
        self.loaded.unit(path)
    }
    fn description(&self, path: &str) -> Option<&str> {
        self.loaded.description(path)
    }
    fn labels(&self, path: &str) -> Option<&Labels> {
        self.loaded.labels(path)
    }
    fn expected(&self, path: &str) -> Option<(f64, f64)> {
        self.loaded.expected(path)
    }
    fn logs(&self, range: Option<(u64, u64)>) -> &Logs {
        self.loaded.logs(range)
    }
    fn announced_actions(&self) -> &Actions {
        self.loaded.announced_actions()
    }
    fn readback(&self, readback: &str) -> Option<(Trace<'_>, Sample)> {
        self.loaded.readback(readback)
    }
    fn readback_samples(&self, readback: Option<&str>) -> usize {
        self.loaded.readback_samples(readback)
    }
}

impl Loading {
    fn note(&self, path: &str, range: (u64, u64), select: Asked, answered: usize) {
        self.queried.borrow_mut().push(Queried {
            path: path.to_owned(),
            range,
            select,
            answered,
        });
    }
}

struct State {
    plot: Plot,
    store: Loading,
    time: TimeRange,
    invoker: Invoker,
}

#[test]
fn a_plot_reads_another_store_and_asks_for_what_it_shows() {
    // verifies REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_READERS
    // verifies REQ_LIB_STORE, REQ_LIB_STORE_ONLY, REQ_LIB_WIDGETS, REQ_VIS_PLOT_M4
    // verifies REQ_VIS_PLOT_SPARSE
    let mut store = Loading::default();
    for second in 0..=40u64 {
        let mut value = Value::default();
        value.set(second as f64);
        store.loaded.ingest(
            "target",
            Input::Sample {
                timestamp: second * 1_000_000_000,
                path: "a",
                value: value.as_ref(),
            },
        );
    }
    assert!(store.pending());
    let mut plot = Plot::default();
    plot.selection()
        .expect("a plot shows traces")
        .0
        .insert("a".to_owned());
    let state = State {
        plot,
        store,
        time: TimeRange::default(),
        invoker: Invoker::default(),
    };
    let mut harness = egui_kittest::Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            |ui, state: &mut State| {
                state
                    .time
                    .update(&state.store, ui.input(|input| input.time));
                let mut context =
                    ViewContext::new(&state.store, &mut state.time, &mut state.invoker);
                state.plot.view(ui, &mut context);
            },
            state,
        );
    harness.run();

    let state = harness.state();
    let shown = state.time.timestamps().expect("data to show");
    // the plot asked for buckets of the shown time range, as fine as it is wide
    let queried = state.store.queried.borrow();
    assert!(queried.iter().any(|queried| {
        queried.path == "a"
            && queried.range == shown
            && matches!(queried.select, Asked::M4(Every::Count(count)) if (2..=2 * 400).contains(&count))
    }));
    // and for raw samples only up to a limit
    assert!(queried.iter().all(|queried| match queried.select {
        Asked::Raw(limit) => limit <= 4 * 2 * 400 && queried.answered <= limit,
        _ => true,
    }));
}

/// A store with 2 000 samples 10 ms apart of a float, an integer, a bool, a text, an
/// array and a record.
fn every_kind() -> Loading {
    use proto::Data;
    let mut store = Loading::default();
    for row in 0..2_000u64 {
        let x = row as f64 / 100.0;
        let fields = [("x", x.sin()), ("y", x.cos())];
        let values = [
            ("f", Data::Float(x.sin())),
            ("i", Data::Int(row as i64 % 7)),
            ("b", Data::Bool(row % 50 < 25)),
            ("s", Data::from(if row % 40 < 20 { "on" } else { "off" })),
            ("a", Data::Array(vec![Data::Float(x.cos()), Data::Float(x)])),
            (
                "r",
                Data::Record(
                    (fields.iter())
                        .map(|&(name, value)| (name.to_owned(), Data::Float(value)))
                        .collect(),
                ),
            ),
        ];
        for (path, data) in values {
            let value = Value::from(&data);
            let timestamp = row * 10_000_000;
            let value = value.as_ref();
            (store.loaded).ingest(
                "target",
                Input::Sample {
                    timestamp,
                    path,
                    value,
                },
            );
        }
    }
    store
}

type Shown = (Vec<Box<dyn Viewable>>, Loading, TimeRange, Invoker);

/// Every kind of view over `store`, drawn, then with a cursor drawn again after the
/// reads noted so far are cleared.
fn every_view(store: Loading) -> egui_kittest::Harness<'static, Shown> {
    use blip_kit::widgets::view::distribution::{Distribution, Show};
    use blip_kit::widgets::view::heatmap::{ArrayMode, Heatmap};
    use blip_kit::widgets::view::stats::{Measurement, Stat};
    use blip_kit::widgets::view::{showing, states::States, table::Table, xy::Xy};
    let mut plot: Plot = showing(["f", "i", "b", "a[0]", "r.x"]);
    plot.stats = [Stat::Mean, Stat::Max, Stat::Frequency, Stat::Duty]
        .map(|stat| Measurement {
            trace: "f".to_owned(),
            stat,
        })
        .into();
    let mut boxes: Distribution = showing(["f", "i"]);
    boxes.show = Show::Both;
    let mut at_cursor: Heatmap = showing(["a"]);
    at_cursor.mode = ArrayMode::AtCursor;
    let views: Vec<Box<dyn Viewable>> = vec![
        Box::new(plot),
        Box::new(showing::<States>(["b", "s", "i"])),
        Box::new(showing::<Table>(["f", "s", "a", "r.x"])),
        Box::new(showing::<Heatmap>(["a"])),
        Box::new(at_cursor),
        Box::new(boxes),
        Box::new(showing::<Xy>(["r.x", "r.y"])),
    ];
    let state: Shown = (views, store, TimeRange::default(), Invoker::default());
    let mut harness = egui_kittest::Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(400.0, 1400.0))
        .build_ui_state(
            |ui, (views, store, time, invoker): &mut Shown| {
                time.update(store, ui.input(|input| input.time));
                for view in views {
                    ui.allocate_ui(egui::vec2(400.0, 190.0), |ui| {
                        view.view(ui, &mut ViewContext::new(store, time, invoker));
                    });
                }
            },
            state,
        );
    harness.run();
    harness.state_mut().2.set_cursor(5.0);
    harness.state().1.queried.borrow_mut().clear();
    harness.run();
    harness
}

#[test]
fn every_view_reads_another_store_through_bounded_queries() {
    // verifies REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_READERS
    // verifies REQ_LIB_STORE_ONLY, REQ_LIB_WIDGETS
    let harness = every_view(every_kind());

    let (_, store, time, _) = harness.state();
    let shown = time.timestamps().expect("data to show");
    let cursor = time.cursor_timestamp().expect("a cursor");
    let queried = store.queried.borrow();
    let asked = |select: fn(&Asked) -> bool| queried.iter().any(|queried| select(&queried.select));
    // each view asked: buckets, runs, the sample at the cursor, a pass (the stats, the
    // distribution and the XY plot)
    assert!(asked(|select| matches!(select, Asked::M4(_))));
    assert!(asked(|select| matches!(select, Asked::Runs(_))));
    assert!(asked(|select| matches!(select, Asked::Scan)));
    assert!(
        queried
            .iter()
            .any(|queried| queried.path == "a" && queried.select == Asked::At)
    );
    for queried in queried.iter() {
        // within the shown time, or the sample at a time
        let (start, stop) = queried.range;
        assert!(
            (shown.0 <= start && stop <= shown.1) || queried.select == Asked::At,
            "{queried:?} of {shown:?} at {cursor}"
        );
        // each answer within its limit or buckets
        let fits = match queried.select {
            Asked::M4(Every::All) => queried.answered <= 1,
            Asked::M4(Every::Count(count)) => queried.answered <= count,
            Asked::M4(Every::Step { step, .. }) => {
                queried.answered as u64 <= (shown.1 - shown.0) / step + 2
            }
            Asked::Scan => true,
            Asked::Runs(limit) | Asked::Raw(limit) => queried.answered <= limit,
            Asked::At => queried.answered <= 1,
        };
        assert!(fits, "{queried:?}");
    }
}

#[test]
fn a_trigger_reads_another_store_from_its_start() {
    // verifies REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_READERS, REQ_LIB_TRIGGERS
    let mut store = Loading::default();
    for second in 0..=40u64 {
        let mut value = Value::default();
        value.set(second as f64);
        store.loaded.ingest(
            "target",
            Input::Sample {
                timestamp: second * 1_000_000_000,
                path: "a",
                value: value.as_ref(),
            },
        );
    }
    let from = 20_000_000_000;
    let condition = Condition::Crosses {
        path: "a".to_owned(),
        level: 30.5,
        edge: Edge::Rising,
    };
    assert_eq!(
        Trigger::new(condition, from).check(&store),
        Some(31_000_000_000)
    );
    // it looks for the hit from its start on, and asks only for the newest sample of all
    let queried = store.queried.borrow();
    assert!(queried.iter().any(|queried| queried.range.0 > from));
    assert!(queried.iter().all(|queried| {
        queried.path == "a" && (queried.range.0 > from || queried.range == (0, u64::MAX))
    }));
}

#[test]
fn every_view_takes_what_fits_of_a_wrong_store() {
    // verifies REQ_LIB_QUERY_CHECKED
    let mut store = every_kind();
    store.wrong = true;
    // the views draw from the wrong answers without a panic
    let harness = every_view(store);
    let queried = harness.state().1.queried.borrow();
    assert!(
        queried
            .iter()
            .any(|queried| queried.select == Asked::Scan && queried.answered > 0)
    );
    assert!(
        (queried.iter())
            .any(|queried| matches!(queried.select, Asked::M4(_)) && queried.answered > 0)
    );
}

#[test]
fn an_xy_view_takes_what_fits_of_more_rows_than_counted() {
    // verifies REQ_LIB_QUERY_CHECKED
    // of 40 961 rows the buckets count 40 000: the view keeps every second up to its
    // 20 000 points, and the last row lies alone in a part of the pass, after those
    let mut store = Loading {
        uncounted: 961,
        ..Loading::default()
    };
    for row in 0..40_961u64 {
        let fields = ["x", "y"].map(|name| (name.to_owned(), proto::Data::Float(row as f64)));
        let value = Value::from(&proto::Data::Record(fields.into()));
        (store.loaded).ingest(
            "target",
            Input::Sample {
                timestamp: row * 100_000,
                path: "r",
                value: value.as_ref(),
            },
        );
    }
    every_view(store);
}

#[test]
fn a_store_that_does_not_count_its_memory_reports_none() {
    // verifies REQ_MEM_REPORT
    assert_eq!(Loading::default().memory(), None);
}

#[test]
fn the_gauge_shows_nothing_for_a_store_without_memory() {
    // verifies REQ_MEM_GAUGE
    use egui_kittest::kittest::Queryable as _;
    let mut chosen = Some(0);
    let mut harness = egui_kittest::Harness::new_ui(|ui| {
        chosen = gauge(ui, &Loading::default(), &[1 << 30]);
    });
    harness.run();
    assert!(harness.query_by_label("Memory").is_none());
    drop(harness);
    assert_eq!(chosen, None);
}
