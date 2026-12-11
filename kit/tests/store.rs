//! The widgets read through the [`Store`] trait only: a store that is not the
//! in-memory one feeds a plot, and sees what the plot asks for.

use blip_kit::store::actions::{Actions, Invoker};
use blip_kit::store::logs::Logs;
use blip_kit::store::numbers::{Labels, Number};
use blip_kit::store::time_base::TimeBase;
use blip_kit::store::triggers::{Condition, Edge, Trigger};
use blip_kit::store::value::Value;
use blip_kit::store::{
    Activity, Agg, Answer, Buckets, Column, Datum, Every, Ingest as _, Input, Loaded, Match,
    MemoryStore, Pick, Query, Rows, Run, Runs, Sample, Select, Store, Trace, Version, from,
};
use blip_kit::widgets::memory::gauge;
use blip_kit::widgets::time::TimeRange;
use blip_kit::widgets::view::plot::Plot;
use blip_kit::widgets::view::{ViewContext, Viewable as _};
use std::cell::RefCell;

/// A query as [`Loading`] notes it, with how many buckets, samples, runs or points its
/// answer held.
#[derive(Debug)]
struct Queried {
    path: String,
    range: (u64, u64),
    select: Asked,
    answered: usize,
}

/// The selection of a query, owned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Asked {
    Buckets(Every),
    At,
    Runs(usize),
    Join(usize),
    Find,
    Raw(usize),
}

/// A store that loads: it keeps what it loaded so far in an in-memory store, notes
/// the queries it is asked for and says that more is on its way.
#[derive(Default)]
struct Loading {
    loaded: MemoryStore,
    queried: RefCell<Vec<Queried>>,
    /// An answer to every query in place of the loaded one, as a store with a mistake
    /// gives it.
    answer: Option<Answer>,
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
    fn query(&self, query: &Query<'_>) -> Loaded<Option<Answer>> {
        let answer = match &self.answer {
            Some(answer) => Some(answer.clone()),
            None => self.loaded.query(query).data,
        };
        let select = match query.select {
            Select::Buckets { every, .. } => Asked::Buckets(every),
            Select::At { .. } => Asked::At,
            Select::Runs { limit, .. } => Asked::Runs(limit),
            Select::Join { max_points, .. } => Asked::Join(max_points),
            Select::Find(_) => Asked::Find,
            Select::Raw { limit } => Asked::Raw(limit),
        };
        let answered = match &answer {
            Some(Answer::Buckets(buckets)) => buckets.starts.len(),
            Some(Answer::Runs(runs)) => runs.runs.len(),
            Some(Answer::Points(points)) => points.len(),
            Some(Answer::Rows(rows)) => rows.samples.len(),
            Some(Answer::Sample(_) | Answer::Hit(_)) => 1,
            None => 0,
        };
        self.queried.borrow_mut().push(Queried {
            path: query.path.to_owned(),
            range: query.range,
            select,
            answered,
        });
        Loaded::partial(answer)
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
    fn logs_in(&self, range: Option<(u64, u64)>) -> Loaded<&Logs> {
        Loaded::partial(self.loaded.logs_in(range).data)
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

struct State {
    plot: Plot,
    store: Loading,
    time: TimeRange,
    invoker: Invoker,
}

#[test]
fn a_plot_reads_another_store_and_asks_for_what_it_shows() {
    // verifies REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_READERS
    // verifies REQ_LIB_WIDGETS, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED, REQ_VIS_PLOT_M4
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
            && matches!(queried.select, Asked::Buckets(Every::Count(count)) if (2..=2 * 400).contains(&count))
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

#[test]
fn every_view_reads_another_store_through_bounded_queries() {
    // verifies REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE, REQ_LIB_QUERY_READERS
    // verifies REQ_LIB_WIDGETS, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
    use blip_kit::widgets::view::distribution::{Distribution, Show};
    use blip_kit::widgets::view::heatmap::{ArrayMode, Heatmap};
    use blip_kit::widgets::view::stats::{Measurement, Stat};
    use blip_kit::widgets::view::{Viewable, showing, states::States, table::Table, xy::Xy};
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
    type Shown = (Vec<Box<dyn Viewable>>, Loading, TimeRange, Invoker);
    let state: Shown = (
        views,
        every_kind(),
        TimeRange::default(),
        Invoker::default(),
    );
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

    let (_, store, time, _) = harness.state();
    let shown = time.timestamps().expect("data to show");
    let cursor = time.cursor_timestamp().expect("a cursor");
    let queried = store.queried.borrow();
    let asked = |select: fn(&Asked) -> bool| queried.iter().any(|queried| select(&queried.select));
    // each view asked: buckets, runs, the sample at the cursor, a join
    assert!(asked(|select| matches!(select, Asked::Buckets(_))));
    assert!(asked(|select| matches!(select, Asked::Runs(_))));
    assert!(asked(|select| matches!(select, Asked::Join(_))));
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
            Asked::Buckets(Every::All) => queried.answered <= 1,
            Asked::Buckets(Every::Count(count)) => queried.answered <= count,
            Asked::Buckets(Every::Step { step, .. }) => {
                queried.answered as u64 <= (shown.1 - shown.0) / step + 2
            }
            Asked::Runs(limit) | Asked::Join(limit) | Asked::Raw(limit) => {
                queried.answered <= limit
            }
            Asked::At | Asked::Find => queried.answered <= 1,
        };
        assert!(fits, "{queried:?}");
    }
}

#[test]
fn a_trigger_reads_another_store_from_its_start() {
    // verifies REQ_LIB_QUERY_FIND, REQ_LIB_QUERY_ONE, REQ_LIB_QUERY_OWNED, REQ_LIB_QUERY_RANGE
    // verifies REQ_LIB_QUERY_READERS, REQ_LIB_TRIGGERS, REQ_LIB_WIDGETS, REQ_MEM_GAUGE
    // verifies REQ_MEM_GAUGE_DROPPED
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
fn an_answer_that_does_not_fit_the_query_is_none() {
    // verifies REQ_LIB_QUERY_BUILDER, REQ_LIB_QUERY_CHECKED, REQ_LIB_QUERY_RUNS
    // verifies REQ_LIB_QUERY_TYPED, REQ_LIB_WIDGETS, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
    let mut store = Loading::default();
    let query = from("a")
        .range(0, 10)
        .aggregate_window(Every::All, &[Agg::Count, Agg::Min]);
    let count = Column::Values(vec![1.0]);
    let min = Column::Selected(vec![Some((5, Number::Float(2.0)))]);
    let buckets = |columns: Vec<Column>, starts: Vec<u64>| {
        Answer::Buckets(Buckets {
            starts,
            lanes: 1,
            columns,
        })
    };
    let sample = Answer::Sample(Sample {
        time: 5,
        value: Datum::Number(Number::Float(2.0)),
    });
    let wrong = [
        sample.clone(),
        buckets(vec![count.clone()], vec![0]),
        buckets(vec![count.clone(), count.clone()], vec![0]),
        buckets(vec![count.clone(), min.clone()], vec![0, 5]),
        Answer::Hit(5),
    ];
    for answer in wrong {
        store.answer = Some(answer.clone());
        assert_eq!(query.of(&store), Loaded::partial(None), "{answer:?}");
    }
    let right = Buckets {
        starts: vec![0],
        lanes: 1,
        columns: vec![count, min],
    };
    store.answer = Some(Answer::Buckets(right.clone()));
    assert_eq!(query.of(&store), Loaded::partial(Some(right)));
    assert_eq!(from("a").at(5, Pick::AtOrBefore).of(&store).data, None);
    store.answer = Some(sample.clone());
    assert!(from("a").at(5, Pick::AtOrBefore).of(&store).data.is_some());
    // more raw samples than the limit
    let Answer::Sample(one) = sample else {
        unreachable!()
    };
    let samples = vec![one.clone(), one];
    store.answer = Some(Answer::Rows(Rows {
        samples,
        more_from: None,
    }));
    let raw = |limit| from("a").range(0, 10).raw(limit).of(&store).data;
    assert_eq!(
        (raw(1), raw(2).map(|rows| rows.samples.len())),
        (None, Some(2))
    );
    // more runs or points than the limit
    let run = Run {
        start: 0,
        end: None,
        value: None,
    };
    store.answer = Some(Answer::Runs(Runs {
        runs: vec![run.clone(), run],
        more_from: None,
    }));
    let runs = |limit| from("a").range(0, 10).runs(0, limit).of(&store).data;
    assert_eq!(
        (runs(1), runs(2).map(|runs| runs.runs.len())),
        (None, Some(2))
    );
    store.answer = Some(Answer::Points(vec![[0.0, 1.0]; 2]));
    let join = |max_points| from("a").range(0, 10).join("b", max_points).of(&store).data;
    assert_eq!(
        (join(1), join(2).map(|points| points.len())),
        (None, Some(2))
    );
    // a match outside the range
    store.answer = Some(Answer::Hit(11));
    let condition = Match::Equals(blip_kit::store::triggers::State::Number(2.0));
    let find = |stop| from("a").range(0, stop).find(&condition).of(&store).data;
    assert_eq!((find(10), find(11)), (None, Some(11)));
}

#[test]
fn a_store_that_does_not_count_its_memory_reports_none() {
    // verifies REQ_LIB_WIDGETS, REQ_MEM_API, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED, REQ_MEM_REPORT
    assert_eq!(Loading::default().memory(), None);
}

#[test]
fn the_gauge_shows_nothing_for_a_store_without_memory() {
    // verifies REQ_LIB_WIDGETS, REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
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
