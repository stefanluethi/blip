//! Measures what the store and the plot cost, as a baseline for changes to how the
//! widgets read the store: how many samples a second the store takes in, and how long a
//! frame of a plot of a long trace takes. Ignored by default, run it with
//!
//! ```sh
//! cargo test --release -p blip-kit --test baseline -- --ignored --nocapture
//! ```
//!
//! The numbers depend on the machine: compare runs of the same machine only.

use blip_kit::store::actions::Invoker;
use blip_kit::store::session::Session;
use blip_kit::widgets::time::TimeRange;
use blip_kit::widgets::view::distribution::Distribution;
use blip_kit::widgets::view::plot::Plot;
use blip_kit::widgets::view::states::States;
use blip_kit::widgets::view::xy::Xy;
use blip_kit::widgets::view::{ViewContext, Viewable};
use std::time::{Duration, Instant};

/// The frame of the float sample `i` of the trace `a`, the samples 1 ms apart.
fn frame(i: u64) -> Vec<u8> {
    let sample = proto::Message::Sample(proto::Sample {
        timestamp: i * 1_000_000,
        path: "a".to_owned(),
        value: proto::Data::Float((i % 1000) as f64),
    });
    serde_cbor_2::to_vec(&sample).expect("a frame")
}

#[test]
#[ignore = "a measurement, run on its own"]
fn ingest_rate() {
    // verifies REQ_LIB_STORE_MEMORY, REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED
    const COUNT: u64 = 2_000_000;
    let frames: Vec<_> = (0..COUNT).map(frame).collect();
    let mut session = Session::recording_from_start();
    let start = Instant::now();
    for frame in &frames {
        session.inbox("target", 0.0).frame(frame);
    }
    let seconds = start.elapsed().as_secs_f64();
    assert!(session.store.has_samples());
    println!(
        "baseline ingest: {COUNT} samples in {seconds:.3} s, {:.2} million samples/s",
        COUNT as f64 / seconds / 1.0e6
    );
}

#[test]
#[ignore = "a measurement, run on its own"]
fn ingest_typed() {
    // verifies REQ_LIB_STORE_MEMORY, REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED
    const COUNT: u64 = 2_000_000;
    let mut session = Session::recording_from_start();
    let start = Instant::now();
    {
        let mut inbox = session.inbox("target", 0.0);
        for i in 0..COUNT {
            inbox.sample(i * 1_000_000, "a", (i % 1000) as f64);
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    assert!(session.store.has_samples());
    println!(
        "baseline ingest typed: {COUNT} samples in {seconds:.3} s, {:.2} million samples/s",
        COUNT as f64 / seconds / 1.0e6
    );
}

#[test]
#[ignore = "a measurement, run on its own"]
fn ingest_unrecorded() {
    // verifies REQ_LIB_STORE_MEMORY, REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED
    const COUNT: u64 = 2_000_000;
    let frames: Vec<_> = (0..COUNT).map(frame).collect();
    let mut session = Session::default();
    let start = Instant::now();
    for frame in &frames {
        session.inbox("target", 0.0).frame(frame);
    }
    let seconds = start.elapsed().as_secs_f64();
    assert!(!session.store.has_samples());
    println!(
        "baseline ingest unrecorded: {COUNT} samples in {seconds:.3} s, {:.2} million samples/s",
        COUNT as f64 / seconds / 1.0e6
    );
}

/// The frame of the block `i` of 100 float samples of the trace `adc`, 1 ms apart.
fn floats_block(i: u64) -> Vec<u8> {
    let block = proto::Message::Samples(proto::Samples {
        path: "adc".to_owned(),
        values: (0..100)
            .map(|k| proto::Data::Float(((i * 100 + k) % 1000) as f64))
            .collect(),
        times: proto::SampleTimes::Period {
            timestamp: i * 100_000_000,
            period: 1_000_000,
        },
    });
    serde_cbor_2::to_vec(&block).expect("a frame")
}

/// The frame of the block `i` of 100 record samples of the trace `imu`, 1 ms apart.
fn records_block(i: u64) -> Vec<u8> {
    let block = proto::Message::Samples(proto::Samples {
        path: "imu".to_owned(),
        values: (0..100)
            .map(|k| {
                proto::Data::Record(vec![
                    (
                        "t".to_owned(),
                        proto::Data::Float(((i * 100 + k) % 1000) as f64 * 0.5),
                    ),
                    (
                        "acc".to_owned(),
                        proto::Data::Array(vec![
                            proto::Data::Float(0.1),
                            proto::Data::Float(0.2),
                            proto::Data::Float(9.8),
                        ]),
                    ),
                    ("mode".to_owned(), proto::Data::String("run".to_owned())),
                ])
            })
            .collect(),
        times: proto::SampleTimes::Period {
            timestamp: i * 100_000_000,
            period: 1_000_000,
        },
    });
    serde_cbor_2::to_vec(&block).expect("a frame")
}

/// Times how long a fresh store with the memory `limit` takes to receive `frames` of
/// `samples` samples, and prints and returns the rate in million samples a second.
fn ingest_blocks_of(what: &str, frames: &[Vec<u8>], samples: u64, limit: u64) -> f64 {
    let mut session = Session::recording_from_start();
    session.store.set_memory_limit(limit);
    let start = Instant::now();
    for frame in frames {
        session.inbox("target", 0.0).frame(frame);
    }
    let seconds = start.elapsed().as_secs_f64();
    assert!(session.store.has_samples());
    let rate = samples as f64 / seconds / 1.0e6;
    println!(
        "baseline ingest blocks of {what}: {samples} samples in {seconds:.3} s, {rate:.2} million samples/s"
    );
    rate
}

#[test]
#[ignore = "a measurement, run on its own"]
fn ingest_blocks() {
    // verifies REQ_LIB_STORE_MEMORY, REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED
    let floats: Vec<_> = (0..20_000).map(floats_block).collect();
    ingest_blocks_of("floats", &floats, 2_000_000, u64::MAX);
    let records: Vec<_> = (0..10_000).map(records_block).collect();
    ingest_blocks_of("records", &records, 1_000_000, u64::MAX);
}

/// Takes in as much with a memory limit of 8 MiB, which drops the oldest data many
/// times, as without a limit, and prints both rates and their ratio.
#[test]
#[ignore = "a measurement, run on its own"]
fn ingest_trimming() {
    // verifies REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED
    let frames: Vec<_> = (0..2_000_000).map(frame).collect();
    let floats: Vec<_> = (0..20_000).map(floats_block).collect();
    for (what, frames) in [("frames", &frames), ("floats", &floats)] {
        let unlimited = ingest_blocks_of(what, frames, 2_000_000, u64::MAX);
        let limited = ingest_blocks_of(what, frames, 2_000_000, 8 << 20);
        println!(
            "baseline ingest trimming {what}: {unlimited:.2} unlimited, {limited:.2} with 8 MiB, ratio {:.2}",
            limited / unlimited
        );
    }
}

/// A view of the samples of a session, kept by the harness between frames.
struct State<V> {
    view: V,
    session: Session,
    time: TimeRange,
    invoker: Invoker,
}

/// The frame of the record sample `i` of the trace `p`, its fields `x` and `y`, the
/// samples 1 ms apart.
fn xy_frame(i: u64) -> Vec<u8> {
    let field = |name: &str, value| (name.to_owned(), proto::Data::Float(value));
    let sample = proto::Message::Sample(proto::Sample {
        timestamp: i * 1_000_000,
        path: "p".to_owned(),
        value: proto::Data::Record(vec![
            field("x", (i % 1000) as f64),
            field("y", (i % 777) as f64),
        ]),
    });
    serde_cbor_2::to_vec(&sample).expect("a frame")
}

/// Times the frames of `view`, 1200 by 600 points, over `count` samples made by
/// `frame`, with `block` more samples taken in before each frame, and prints the mean
/// in ms. The window shows as long a time as all first samples and follows the newest.
fn frame_time<V: Viewable + 'static>(
    what: &str,
    view: V,
    frame: fn(u64) -> Vec<u8>,
    count: u64,
    block: u64,
) {
    let mut session = Session::recording_from_start();
    for i in 0..count {
        session.inbox("target", 0.0).frame(&frame(i));
    }
    let mut time = TimeRange::default();
    // show all of the trace, the most a view reads
    time.update(&session.store, 0.0);
    time.fit(&session.store);
    let state = State {
        view,
        session,
        time,
        invoker: Invoker::default(),
    };
    let mut harness = egui_kittest::Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(1200.0, 600.0))
        .build_ui_state(
            |ui, state: &mut State<V>| {
                let mut context =
                    ViewContext::new(&state.session.store, &mut state.time, &mut state.invoker);
                state.view.view(ui, &mut context);
            },
            state,
        );
    let mut next = count;
    let mut step = |harness: &mut egui_kittest::Harness<'_, State<V>>| {
        let state = harness.state_mut();
        let mut inbox = state.session.inbox("target", 0.0);
        for i in next..next + block {
            inbox.frame(&frame(i));
        }
        drop(inbox);
        next += block;
        state.time.update(&state.session.store, 0.0);
        let start = Instant::now();
        harness.step();
        start.elapsed()
    };
    // the first frames lay out and fill caches
    for _ in 0..5 {
        step(&mut harness);
    }
    // up to 200 frames, fewer of a slow view
    let (mut frames, mut spent) = (0_u32, Duration::ZERO);
    while frames < 200 && (frames < 10 || spent < Duration::from_secs(10)) {
        spent += step(&mut harness);
        frames += 1;
    }
    let millis = spent.as_secs_f64() * 1.0e3 / f64::from(frames);
    println!(
        "baseline {what}: {millis:.3} ms a frame of {count} samples, 1200 points wide, \
         {block} taken in before each, {frames} frames"
    );
}

/// A view of the kind `V` as a preset or a layout file describes it.
fn view_of<V: serde::de::DeserializeOwned>(json: serde_json::Value) -> V {
    serde_json::from_value(json).expect("a view")
}

#[test]
#[ignore = "a measurement, run on its own"]
fn plot_frame_time() {
    // verifies REQ_LIB_STORE_MEMORY, REQ_MEM_BLOCKS_SPEED, REQ_MEM_SPEED, REQ_VIS_LIVE_RUNS
    let plot: Plot = view_of(serde_json::json!({ "traces": ["a"] }));
    frame_time("plot", plot, frame, 10_000_000, 0);
}

/// The frame time of a plot with all stats of its trace, while samples arrive, so
/// that the stats are measured anew each frame; and of the plot alone, to compare.
#[test]
#[ignore = "a measurement, run on its own"]
fn stats_frame_time() {
    let stats: Vec<_> = [
        "Min",
        "Max",
        "PkPk",
        "Mean",
        "Rms",
        "StdDev",
        "Frequency",
        "Period",
        "Duty",
    ]
    .map(|stat| serde_json::json!({ "trace": "a", "stat": stat }))
    .into();
    for count in [1_000_000, 10_000_000] {
        for (what, stats) in [("plot live", vec![]), ("stats", stats.clone())] {
            let plot: Plot = view_of(serde_json::json!({ "traces": ["a"], "stats": stats }));
            frame_time(what, plot, frame, count, 100);
        }
    }
}

/// The frame time of the bars and of the boxes of a distribution of 10 million
/// samples while samples arrive, so that the boxes are measured anew each frame.
#[test]
#[ignore = "a measurement, run on its own"]
fn distribution_frame_time() {
    for show in ["Bars", "Boxes"] {
        let distribution: Distribution =
            view_of(serde_json::json!({ "traces": ["a"], "show": show }));
        frame_time(
            &format!("distribution {show}"),
            distribution,
            frame,
            10_000_000,
            100,
        );
    }
}

/// The frame of the sample `i` of the trace `a`, a state that changes every 100 s, the
/// samples 1 ms apart.
fn state_frame(i: u64) -> Vec<u8> {
    let sample = proto::Message::Sample(proto::Sample {
        timestamp: i * 1_000_000,
        path: "a".to_owned(),
        value: proto::Data::Uint(i / 100_000),
    });
    serde_cbor_2::to_vec(&sample).expect("a frame")
}

/// The frame time of the states of a trace of 1 million samples while samples arrive.
#[test]
#[ignore = "a measurement, run on its own"]
fn states_frame_time() {
    let states: States = view_of(serde_json::json!({ "traces": ["a"] }));
    frame_time("states", states, state_frame, 1_000_000, 100);
}

/// The frame time of an XY plot of 1 million samples of `x` and `y`, of which it joins
/// at most 20 000, while samples arrive.
#[test]
#[ignore = "a measurement, run on its own"]
fn xy_frame_time() {
    let xy: Xy = view_of(serde_json::json!({
        "traces": ["p.x", "p.y"],
        "xs": ["p.x"],
        "against": { "p.y": "p.x" },
    }));
    frame_time("xy", xy, xy_frame, 1_000_000, 100);
}
