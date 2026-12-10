//! Renders the screenshots of the documentation, from a fixed recording and preset, in
//! the light and the dark theme, with wgpu:
//!
//! ```text
//! cd doc && make screenshots
//! ```
//!
//! which runs `TZ=UTC cargo test -p blip --release --features screenshots -- --ignored
//! screenshots` (a release build, so that the menu bar does not warn of a debug build). The PNGs go to `doc/source/screenshots`, `name.png` in the light theme
//! and `name-dark.png` in the dark one. `BLIP_SCREENSHOTS_DIR` (`make screenshots
//! SCREENSHOTS_DIR=…`) writes them to another directory instead, e.g. to compare them
//! with the committed ones. The times are shown in UTC, so they do not
//! depend on the time zone of the machine.
//!
//! The recording `tests/data/demo.blip` is 30 s of the outpost's simulator while a
//! script invoked some of its actions, the preset `tests/data/demo-presets.json`
//! shows it; both can also be opened in blip. The window is rendered connected to a
//! WebSocket server in the test that sends the recording, on port 3000 where blip
//! looks for an outpost by default (or another port while an outpost runs there); the
//! views and panels are rendered on their own.

use super::view::{NO_PLOTS, View, ViewContext, Viewable};
use super::*;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const RECORDING: &[u8] = include_bytes!("../../tests/data/demo.blip");
const PRESETS: &[u8] = include_bytes!("../../tests/data/demo-presets.json");

/// Pixels per point of the screenshots, for sharp images on high density screens.
const PIXELS_PER_POINT: f32 = 2.0;
/// The size of the window in points.
const WINDOW: egui::Vec2 = egui::vec2(1440.0, 900.0);
/// The size of a view on its own in points.
const VIEW: egui::Vec2 = egui::vec2(720.0, 380.0);
/// The messages per second the menu bar shows, about those of the simulator.
const RATE: f64 = 312.0;

/// `doc/source/screenshots`, or the directory in `BLIP_SCREENSHOTS_DIR`.
fn output_dir() -> PathBuf {
    std::env::var_os("BLIP_SCREENSHOTS_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../doc/source/screenshots")
        })
}

/// The messages of the recording, one after another.
fn messages() -> Vec<Vec<u8>> {
    let mut messages = vec![];
    model::recording::read_file(RECORDING, |_, message| messages.push(message.to_vec()))
        .expect("the demo recording can be read");
    messages
}

/// A model that received the recording, while recording.
fn demo_model() -> model::MemoryStore {
    let mut session = model::session::Session::recording_from_start();
    for message in messages() {
        session.inbox("", 0.0).frame(&message);
    }
    session.store
}

/// Hands `message` to `model`, received from the connection without a name, while
/// recording.
fn send(model: &mut model::MemoryStore, message: &proto::Message) {
    let mut session = model::session::Session::new(std::mem::take(model));
    session.recording = true;
    session.inbox("", 0.0).message(message);
    *model = session.store;
}

/// The demo model with what targets say about two traces: the unit, description and
/// expected range of the motor speed, and the description and labels of a mode trace,
/// which has a sample every 2 s.
fn metadata_model() -> model::MemoryStore {
    let mut model = demo_model();
    send(
        &mut model,
        &proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "motor.speed_rpm".to_owned(),
            unit: "rpm".to_owned(),
            description: "Speed of the motor shaft, measured by the encoder".to_owned(),
            range: Some(proto::ExpectedRange {
                min: 0.0,
                max: 3000.0,
            }),
            ..Default::default()
        }),
    );
    send(
        &mut model,
        &proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "motor/mode".to_owned(),
            description: "Operating mode of the motor controller".to_owned(),
            labels: [(0, "Idle"), (1, "Ramp"), (2, "Run"), (3, "Fault")]
                .into_iter()
                .map(|(number, label)| (number, label.to_owned()))
                .collect(),
            ..Default::default()
        }),
    );
    let (oldest, newest) = model.time_span().expect("the recording has data");
    let period = 2_000_000_000;
    let values = (0..=(newest - oldest) / period)
        .map(|i| proto::Data::Uint([0, 1, 2, 2, 2, 2, 1, 0, 3, 0][i as usize % 10]))
        .collect();
    send(
        &mut model,
        &proto::Message::Samples(proto::Samples {
            path: "motor/mode".to_owned(),
            values,
            times: proto::SampleTimes::Period {
                timestamp: oldest,
                period,
            },
        }),
    );
    model
}

/// The metadata model with a long description of the mode trace, which wraps in a
/// tooltip.
fn long_description_model() -> model::MemoryStore {
    let mut model = metadata_model();
    send(
        &mut model,
        &proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "motor/mode".to_owned(),
            description: "Operating mode of the motor controller: it idles until enabled, \
                          ramps the speed up to the setpoint, runs there, and drops into \
                          fault when the current limit trips"
                .to_owned(),
            labels: [(0, "Idle"), (1, "Ramp"), (2, "Run"), (3, "Fault")]
                .into_iter()
                .map(|(number, label)| (number, label.to_owned()))
                .collect(),
            ..Default::default()
        }),
    );
    model
}

/// The demo model with the metadata of `motor/current`, a trace the target declared
/// that has no samples.
fn declared_model() -> model::MemoryStore {
    let mut model = demo_model();
    send(
        &mut model,
        &proto::Message::TraceMetadata(proto::TraceMetadata {
            path: "motor/current".to_owned(),
            unit: "A".to_owned(),
            description: "Current of the motor winding".to_owned(),
            range: Some(proto::ExpectedRange {
                min: 0.0,
                max: 10.0,
            }),
            ..Default::default()
        }),
    );
    model
}

fn demo_layout() -> layout::Layout {
    let mut presets = presets::read("demo-presets.json", PRESETS).expect("the demo presets read");
    layout::Layout::from_saved(presets.remove(0).layout)
}

/// Renders the harness in the light and the dark theme, to `name.png` and
/// `name-dark.png`.
fn save_both<State>(harness: &mut Harness<'_, State>, name: &str) {
    save_both_with(harness, name, render);
}

fn render<State>(harness: &mut Harness<'_, State>) -> image::RgbaImage {
    (harness.render()).expect("rendering with wgpu works, see doc/README.md")
}

/// [`save_both`] with the image that `render` makes of the harness.
fn save_both_with<State>(
    harness: &mut Harness<'_, State>,
    name: &str,
    render: impl Fn(&mut Harness<'_, State>) -> image::RgbaImage,
) {
    let dir = output_dir();
    std::fs::create_dir_all(&dir).expect("the screenshots directory can be created");
    for (theme, suffix) in [(egui::Theme::Light, ""), (egui::Theme::Dark, "-dark")] {
        harness.ctx.set_theme(theme);
        harness.run_steps(4);
        let image = render(harness);
        let path = dir.join(format!("{name}{suffix}.png"));
        // opaque, so without the alpha channel, which makes the files smaller
        let image = image::DynamicImage::ImageRgba8(image).into_rgb8();
        image.save(&path).expect("the screenshot can be saved");
        println!("wrote {}", path.display());
    }
}

/// Paints the whole screen in `color`, also where the frame of a harness leaves it
/// unpainted.
fn paint_background(ui: &egui::Ui, color: egui::Color32) {
    let screen = ui.ctx().content_rect();
    (ui.ctx().layer_painter(egui::LayerId::background())).rect_filled(screen, 0.0, color);
}

/// Steps the harness until `done` or panics after a few seconds.
fn step_until<State>(harness: &mut Harness<'_, State>, what: &str, done: impl Fn(&State) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(harness.state()) {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Serves one client on `listener`: once `go` arrives, sends it all `messages` in
/// batches, as an outpost passing on a target's batches would, then reads what it
/// sends until it disconnects.
fn serve(listener: TcpListener, messages: Vec<Vec<u8>>, go: mpsc::Receiver<()>) {
    let (stream, _) = listener.accept().expect("blip connects");
    let mut socket = tungstenite::accept(stream).expect("a WebSocket handshake");
    go.recv().ok();
    for batch in messages.chunks(100) {
        if socket
            .send(tungstenite::Message::Binary(batch.concat().into()))
            .is_err()
        {
            return;
        }
    }
    while socket.read().is_ok() {}
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_window() {
    // where blip looks for an outpost by default, or any free port if an outpost is
    // running there, which then shows in the address
    let listener = TcpListener::bind("127.0.0.1:3000")
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))
        .expect("a port to serve the recording on");
    let address = format!(
        "ws://127.0.0.1:{}/ws/outpost",
        listener.local_addr().expect("a bound port").port()
    );
    let messages = messages();
    let total = messages.len();
    let (go, wait) = mpsc::channel();
    std::thread::spawn(move || serve(listener, messages, wait));

    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(WINDOW)
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_eframe(|cc| App::new(cc, Start::default()));
    let app = harness.state_mut();
    app.layout = demo_layout();
    app.connections.set_saved(
        vec![connections::Connection {
            name: "outpost".to_owned(),
            address,
        }],
        &mut app.state.session,
    );
    harness.run_steps(2);

    // connect as the user does, from the list of the connection chip, then record
    harness.get_by_label("Connections").click();
    harness.run_steps(2);
    harness.get_by_label_contains("ws://127.0.0.1:").click();
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    // no pointer left over the panel in the screenshots
    harness.event(egui::Event::PointerGone);
    step_until(&mut harness, "the connection", |app| {
        app.connections.is_connected()
    });
    harness.state_mut().state.set_recording(true, true);
    go.send(()).expect("the server waits");
    step_until(&mut harness, "the recording", |app| {
        app.state.session.recorder.messages() >= total
    });
    // the live window runs on past the newest data from the frame it arrived in, which
    // varies from run to run: pause and go live again to run on from a known frame
    harness.state_mut().state.time.toggle_play();
    harness.step();
    harness.state_mut().state.time.go_live();

    let app = harness.state_mut();
    app.layout.select_named("Motor speed");
    // the rate measured in the test says nothing, as the recording arrives at once
    app.rate = MessageRate {
        start: Some(f64::INFINITY),
        count: 0,
        per_second: Some(RATE),
    };
    harness.run_steps(4);
    save_both(&mut harness, "window");

    let app = harness.state_mut();
    app.layout.select_named("Sensors");
    app.layout.select_named("Robot");
    harness.run_steps(4);
    save_both(&mut harness, "window-sensors");
}

/// What a view on its own is shown with.
struct ViewShot {
    model: model::MemoryStore,
    time: time::TimeRange,
    invoker: model::actions::Invoker,
    view: View,
}

/// Renders the view of `json`, the saved form of a view, on its own, with the last
/// 20 s of the recording and the cursor 6 s before its end.
fn view_shot(name: &str, json: &str) {
    view_shot_of(name, demo_model(), json, None);
}

/// Renders the view of `json` on its own as [`view_shot`] does, with the last 20 s of
/// `model`, and the pointer at `hover` if given.
fn view_shot_of(name: &str, model: model::MemoryStore, json: &str, hover: Option<egui::Pos2>) {
    view_shot_with(name, model, json, |harness| {
        if let Some(at) = hover {
            harness.hover_at(at);
            // long enough for the tooltip to open
            harness.run_steps(40);
        }
    });
}

/// Renders the view as [`view_shot_of`] does, after `act` acted on the harness.
fn view_shot_with(
    name: &str,
    model: model::MemoryStore,
    json: &str,
    act: impl FnOnce(&mut Harness<'_, ViewShot>),
) {
    let mut time = time::TimeRange::default();
    time.fit(&model);
    let latest = time.latest().expect("the recording has data");
    time.pan_zoom(latest - 20.0, latest);
    time.set_cursor(latest - 6.0);
    let mut invoker = model::actions::Invoker::default();
    // the actions of the recording, which has no connection names, are connected
    invoker.connected.insert(String::new());
    invoker.recording = true;
    let view = serde_json::from_str(json).expect("a view");
    let shot = ViewShot {
        model,
        time,
        invoker,
        view,
    };

    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(VIEW)
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, shot: &mut ViewShot| {
                let now = ui.input(|input| input.time);
                shot.time.update(&shot.model, now);
                let tokens = ui.tokens();
                // the canvas behind the card, as in the app
                paint_background(ui, tokens.canvas);
                egui::Frame::NONE
                    .fill(tokens.card)
                    .corner_radius(4)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        let mut context =
                            ViewContext::new(&shot.model, &mut shot.time, &mut shot.invoker);
                        shot.view.view(ui, &mut context);
                    });
            },
            shot,
        );
    harness.run_steps(4);
    act(&mut harness);
    save_both(&mut harness, name);
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_views() {
    let views = [
        (
            "view-plot",
            r#"{"name": "Pose", "kind": {"Plot": {"traces": ["robot/pose.x", "robot/pose.y", "robot/pose.heading"]}}}"#,
        ),
        (
            "view-states",
            r#"{"name": "States", "kind": {"States": {"traces": ["motor.enabled", "motor.state", "simulator/log_level"]}}}"#,
        ),
        (
            "view-table",
            r#"{"name": "Values", "kind": {"Table": {"traces": ["motor.enabled", "motor.speed_rpm", "motor.state", "robot/pose.heading", "robot/pose.x", "robot/pose.y", "sensor/temperature", "imu.acc", "imu.gyro"]}}}"#,
        ),
        (
            "view-xy",
            r#"{"name": "Robot", "kind": {"Xy": {"traces": ["robot/pose.x", "robot/pose.y"], "xs": ["robot/pose.x"], "against": {"robot/pose.y": "robot/pose.x"}, "equal_axes": true}}}"#,
        ),
        (
            "view-distribution",
            r#"{"name": "Pose spread", "kind": {"Distribution": {"traces": ["robot/pose.x", "robot/pose.y"], "markers": "MeanSigma"}}}"#,
        ),
        (
            "view-distribution-boxes",
            r#"{"name": "Pose spread", "kind": {"Distribution": {"traces": ["robot/pose.x", "robot/pose.y", "robot/pose.heading"], "show": "Boxes"}}}"#,
        ),
        (
            "view-distribution-both",
            r#"{"name": "Pose spread", "kind": {"Distribution": {"traces": ["robot/pose.x", "robot/pose.y"], "show": "Both"}}}"#,
        ),
        (
            "view-plot-empty",
            r#"{"name": "Pose", "kind": {"Plot": {"traces": []}}}"#,
        ),
        (
            "view-table-empty",
            r#"{"name": "Values", "kind": {"Table": {"traces": []}}}"#,
        ),
        (
            "view-heatmap-grid",
            r#"{"name": "Thermal", "kind": {"Heatmap": {"traces": ["thermal/frame"]}}}"#,
        ),
        (
            "view-logs",
            r#"{"name": "Log", "kind": {"Logs": {}}, "wildcards": [""]}"#,
        ),
        (
            "view-actions",
            r#"{"name": "Actions", "kind": {"Actions": {"shown": ["motor/enable", "motor/speed", "thermal/ambient", "log/level", "log/message", "imu/calibrate"]}}}"#,
        ),
    ];
    for (name, json) in views {
        view_shot(name, json);
    }
    // bands that write the labels a target declares
    view_shot_of(
        "view-states-labels",
        metadata_model(),
        r#"{"name": "Motor", "kind": {"States": {"traces": ["motor.state", "motor/mode"]}}}"#,
        None,
    );
    // the tooltip over the lower band row: the label, the number faint, and the
    // description of the trace
    view_shot_of(
        "view-states-labels-tooltip",
        metadata_model(),
        r#"{"name": "Motor", "kind": {"States": {"traces": ["motor.state", "motor/mode"]}}}"#,
        Some(egui::pos2(360.0, 270.0)),
    );

    // the plot of a labelled trace: the tooltip writes the label, the number faint, and
    // the description wrapped
    view_shot_of(
        "view-plot-labels-tooltip",
        long_description_model(),
        r#"{"name": "Motor", "kind": {"Plot": {"traces": ["motor.speed_rpm", "motor/mode"]}}}"#,
        Some(egui::pos2(345.0, 345.0)),
    );
    // label cells in the table
    view_shot_of(
        "view-table-labels",
        metadata_model(),
        r#"{"name": "Values", "kind": {"Table": {"traces": ["motor.speed_rpm", "motor.state", "motor/mode"]}}}"#,
        None,
    );

    // a plot of a declared trace without samples: its legend and its expected range
    view_shot_of(
        "view-plot-declared",
        declared_model(),
        r#"{"name": "Motor", "kind": {"Plot": {"traces": ["motor/current"]}}}"#,
        None,
    );
    // a table with a declared trace, marked as in the tree
    view_shot_of(
        "view-table-declared",
        declared_model(),
        r#"{"name": "Values", "kind": {"Table": {"traces": ["motor.speed_rpm", "motor.state", "motor/current"]}}}"#,
        None,
    );

    // boxes of loop timings at their edge cases: many outliers, a long name, no
    // samples in the window, all samples equal, and a fixed value range that one box
    // lies beyond and one whisker is cut at
    view_shot_of(
        "view-distribution-boxes-edges",
        timing_model(),
        r#"{"name": "Loop timing", "kind": {"Distribution": {"traces": ["loop/period", "motor/current_controller_integrator_feedback_period_measured", "sensor/sample_period", "timer/fixed_tick", "comms/poll_period", "adc/conversion"], "show": "Boxes", "range": [900.0, 1100.0]}}}"#,
        None,
    );
    // the tooltip of the middle one of three boxes, under the pointer
    view_shot_of(
        "view-distribution-box-tooltip",
        timing_model(),
        r#"{"name": "Loop timing", "kind": {"Distribution": {"traces": ["adc/conversion", "loop/period", "motor/current_controller_integrator_feedback_period_measured"], "show": "Boxes"}}}"#,
        Some(VIEW.to_pos2() * 0.5),
    );
    // the tooltip of a plot and of a heatmap cell, under the pointer
    view_shot_of(
        "view-plot-tooltip",
        demo_model(),
        r#"{"name": "Pose", "kind": {"Plot": {"traces": ["robot/pose.x", "robot/pose.y", "robot/pose.heading"]}}}"#,
        Some(VIEW.to_pos2() * 0.5),
    );
    view_shot_of(
        "view-heatmap-grid-tooltip",
        demo_model(),
        r#"{"name": "Thermal", "kind": {"Heatmap": {"traces": ["thermal/frame"]}}}"#,
        Some(VIEW.to_pos2() * 0.5),
    );
    // the filter of the path column, open, with records at several paths
    let mut model = demo_model();
    let (_, newest) = model.time_span().expect("the recording has data");
    for (seconds, path, level, message) in [
        (9, "log/imu", 3, "accelerometer saturated on z"),
        (7, "log/motor/left", 2, "speed limit reached"),
        (4, "log/motor/right", 4, "overcurrent 4.2 A"),
    ] {
        let record = proto::Message::Log(proto::LogRecord {
            timestamp: newest - seconds * 1_000_000_000,
            path: path.to_owned(),
            level,
            message: message.to_owned(),
        });
        send(&mut model, &record);
    }
    view_shot_with(
        "view-logs-path-filter",
        model,
        r#"{"name": "Log", "kind": {"Logs": {}}, "wildcards": [""]}"#,
        |harness| {
            let header = format!("Path {}", egui_phosphor::regular::CARET_DOWN);
            harness.get_by_label(&header).click();
            harness.run_steps(4);
        },
    );
}

/// Renders the traces panel of [`declared_model`] with the view `view` of the demo
/// layout selected and `checked` checked for it besides its own traces.
fn declared_panel_shot(name: &str, view: &str, checked: &[&str]) {
    let mut app = App::default();
    app.state.session.store = declared_model();
    app.layout = demo_layout();
    app.layout.select_named(view);
    let view = app.layout.selected_view_mut().expect("a selected view");
    let selection = view.selection_mut().expect("the view picks traces");
    selection
        .paths
        .extend(checked.iter().map(|path| path.to_string()));
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 640.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, app: &mut App| {
                paint_background(ui, ui.visuals().panel_fill);
                app.traces_panel_ui(ui);
            },
            app,
        );
    harness.run_steps(4);
    save_both(&mut harness, name);
}

/// A model of 30 s of loop timings in µs at 100 Hz, made up for the edge cases of the
/// boxes, see [`screenshots_views`].
fn timing_model() -> model::MemoryStore {
    // a fixed sequence of pseudo random numbers in [0, 1), xorshift
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    // about normal around 0 with a spread of about `sigma`
    let mut normal = move |sigma: f64| (random() + random() + random() - 1.5) * 2.0 * sigma;
    let mut model = model::MemoryStore::default();
    let append = |model: &mut model::MemoryStore, path: &str, seconds: f64, value: f64| {
        model.traces.append(&proto::Sample {
            timestamp: (seconds * 1.0e9).round() as u64,
            path: path.to_owned(),
            value: proto::Data::Float(value),
        });
    };
    for index in 0..3000 {
        let seconds = f64::from(index) * 0.01;
        // jitter with a spike in every tenth sample, early or late
        let spike = if index % 10 == 3 {
            let size = 35.0 + 55.0 * (f64::from(index % 70) / 70.0);
            if index % 20 == 3 { size } else { -size }
        } else {
            0.0
        };
        append(
            &mut model,
            "loop/period",
            seconds,
            1003.7 + normal(4.0) + spike,
        );
        append(
            &mut model,
            "motor/current_controller_integrator_feedback_period_measured",
            seconds,
            1024.3 + normal(12.0),
        );
        // only in the first 5 s, before the shown window
        if seconds < 5.0 {
            append(
                &mut model,
                "sensor/sample_period",
                seconds,
                997.0 + normal(3.0),
            );
        }
        append(&mut model, "timer/fixed_tick", seconds, 987.0);
        // beyond the value range
        append(
            &mut model,
            "comms/poll_period",
            seconds,
            1183.0 + normal(9.0),
        );
        // the lower whisker below the value range
        append(&mut model, "adc/conversion", seconds, 945.6 + normal(30.0));
    }
    for path in [
        "loop/period",
        "motor/current_controller_integrator_feedback_period_measured",
        "sensor/sample_period",
        "timer/fixed_tick",
        "comms/poll_period",
        "adc/conversion",
    ] {
        send(
            &mut model,
            &proto::Message::TraceMetadata(proto::TraceMetadata {
                path: path.to_owned(),
                unit: "µs".to_owned(),
                ..Default::default()
            }),
        );
    }
    model
}

/// What a layout is shown with.
struct LayoutShot {
    model: model::MemoryStore,
    time: time::TimeRange,
    invoker: model::actions::Invoker,
    layout: layout::Layout,
}

/// Renders the layout of `json`, the saved form of a layout, `size` large, with the
/// last 20 s of the recording and the cursor 6 s before its end.
fn layout_shot(name: &str, size: egui::Vec2, json: &str) {
    let model = demo_model();
    let mut time = time::TimeRange::default();
    time.fit(&model);
    let latest = time.latest().expect("the recording has data");
    time.pan_zoom(latest - 20.0, latest);
    time.set_cursor(latest - 6.0);
    let saved = serde_json::from_str(json).expect("a layout");
    let shot = LayoutShot {
        model,
        time,
        invoker: model::actions::Invoker::default(),
        layout: layout::Layout::from_saved(saved),
    };
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(size)
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, shot: &mut LayoutShot| {
                let now = ui.input(|input| input.time);
                shot.time.update(&shot.model, now);
                paint_background(ui, ui.tokens().canvas);
                egui::Frame::NONE
                    .inner_margin(CENTRE_MARGIN)
                    .show(ui, |ui| {
                        let mut context =
                            ViewContext::new(&shot.model, &mut shot.time, &mut shot.invoker);
                        shot.layout.ui(ui, &mut context);
                    });
            },
            shot,
        );
    harness.run_steps(4);
    save_both(&mut harness, name);
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_layouts() {
    // a sideways distribution linked to the plot beside it, view 0, showing its traces,
    // as bars and as boxes
    for (name, show) in [
        ("view-distribution-sideways", "Bars"),
        ("view-distribution-boxes-sideways", "Boxes"),
    ] {
        layout_shot(name, egui::vec2(1000.0, 380.0), &linked_distribution(show));
    }
    // a plot beside a group of two tabs of a view each, which lie in one card with their
    // tab row
    layout_shot("layout-nested-tabs", egui::vec2(1000.0, 380.0), NESTED_TABS);
}

/// The saved form of a layout of a group of two tabs, the first holding the plot
/// "Acceleration" beside the tab group "Motor" of two tabs that hold a view each.
const NESTED_TABS: &str = r#"{"Group": {"name": "Pages", "kind": "Tabs", "active": 0, "children": [
  {"Group": {"name": "Overview", "kind": "Horizontal", "shares": [1.0, 1.2], "children": [
    {"View": {"name": "Acceleration", "kind": {"Plot": {"traces": ["imu.acc[0]", "imu.acc[1]", "imu.acc[2]"]}}}},
    {"Group": {"name": "Motor", "kind": "Tabs", "active": 0, "children": [
      {"Group": {"name": "Speed", "kind": "Vertical", "children": [
        {"View": {"name": "Motor speed", "kind": {"Plot": {"traces": ["motor.speed_rpm"], "interpolation": "Step"}}}}
      ]}},
      {"Group": {"name": "State", "kind": "Vertical", "children": [
        {"View": {"name": "Motor state", "kind": {"States": {"traces": ["motor.enabled", "motor.state", "simulator/log_level"]}}}}
      ]}}
    ]}}
  ]}},
  {"Group": {"name": "Sensors", "kind": "Vertical", "children": []}}
]}}"#;

/// The saved form of a layout of the plot "Motor speed" and the sideways distribution
/// "Speed spread" linked to it, showing `show`.
fn linked_distribution(show: &str) -> String {
    format!(
        r#"{{"Group": {{"name": "Motor", "kind": "Horizontal", "shares": [1.8, 1.0], "children": [
            {{"View": {{"name": "Motor speed", "kind": {{"Plot": {{"traces": ["motor.speed_rpm"]}}}}}}}},
            {{"View": {{"name": "Speed spread", "kind": {{"Distribution": {{"show": "{show}", "orientation": "Sideways", "link": 0}}}}}}}}
        ]}}}}"#
    )
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_panels() {
    // the traces panel, choosing the traces of a plot
    let mut app = App::default();
    app.state.session.store = demo_model();
    app.layout = demo_layout();
    app.layout.select_named("Acceleration");
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 520.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, app: &mut App| {
                // the panels are drawn on their own fill
                paint_background(ui, ui.visuals().panel_fill);
                app.traces_panel_ui(ui);
            },
            app,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-traces");
    // the search in what the view can show, with the count of the checked ones it hides
    harness.state_mut().trace_scope = view::trace_selection::Scope::Showable;
    harness.state_mut().trace_search = "gyro".to_owned();
    harness.run_steps(4);
    save_both(&mut harness, "panel-traces-scope");
    // a search that matches nothing
    harness.state_mut().trace_search = "zzz".to_owned();
    harness.run_steps(4);
    save_both(&mut harness, "panel-traces-empty");
    // a narrow panel, in Checked
    harness.set_size(egui::vec2(180.0, 520.0));
    harness.state_mut().trace_scope = view::trace_selection::Scope::Checked;
    harness.state_mut().trace_search.clear();
    harness.run_steps(4);
    save_both(&mut harness, "panel-traces-narrow");
    // no view selected: a plain list
    harness.set_size(egui::vec2(300.0, 520.0));
    harness.state_mut().layout = demo_layout();
    harness.run_steps(4);
    save_both(&mut harness, "panel-traces-no-view");

    // a trace the target declared without samples, and a checked one that is neither
    // received nor declared
    declared_panel_shot(
        "panel-traces-declared",
        "Acceleration",
        &["motor/current", "motor/torque"],
    );
    // a heatmap can show no declared trace before its samples tell it is an array
    declared_panel_shot("heatmap-declared", "Thermal camera", &[]);

    // the bottom panel while recording, live
    let mut state = State::default();
    state.session.store = demo_model();
    state.session.recording = true;
    state.time.update(&state.session.store, 0.0);
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(1200.0, 76.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, state: &mut State| {
                let now = ui.input(|input| input.time);
                state.time.update(&state.session.store, now);
                paint_background(ui, ui.visuals().panel_fill);
                state.bottom_ui(ui, true);
            },
            state,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-time");

    // the timeline zoomed in on the newest 12 s, so that the live window of 20 s goes
    // on beyond its left edge
    let latest = harness
        .state()
        .time
        .latest()
        .expect("the recording has data");
    harness.state_mut().time.pan_zoom(latest - 20.0, latest);
    harness.hover_at(egui::pos2(1188.0, 62.0));
    // steps, as the live window asks for the next frame without end
    harness.run_steps(4);
    let ctx = harness.ctx.clone();
    let input = harness.input_mut();
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 180.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
        source: egui::MouseWheelSource::Wheel,
    });
    time::take_wheel(&ctx, input);
    harness.run_steps(4);
    harness.input_mut().events.push(egui::Event::PointerGone);
    save_both(&mut harness, "panel-time-zoomed");

    // the bottom panel while connected, not recording and without data: Record is
    // inverted, as what arrives is dropped
    let mut state = State::default();
    state.session.invoker.connected.insert(String::new());
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(1200.0, 76.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, state: &mut State| {
                let now = ui.input(|input| input.time);
                state.time.update(&state.session.store, now);
                paint_background(ui, ui.visuals().panel_fill);
                state.bottom_ui(ui, true);
            },
            state,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-time-connected");

    // the properties of a sideways distribution showing boxes, linked to a plot
    let mut layout = layout::Layout::from_saved(
        serde_json::from_str(&linked_distribution("Boxes")).expect("a layout"),
    );
    layout.select_named("Speed spread");
    let model = demo_model();
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 560.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            move |ui, layout: &mut layout::Layout| {
                paint_background(ui, ui.visuals().panel_fill);
                let connected = Default::default();
                let context = view::PropertiesContext {
                    store: &model,
                    connected: &connected,
                    plots: &NO_PLOTS,
                };
                layout.properties_ui(ui, &context);
            },
            layout,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-properties-distribution");

    // the properties of a plot of traces the target describes
    let mut layout = layout::Layout::from_saved(
        serde_json::from_str(
            r#"{"View": {"name": "Motor", "kind": {"Plot": {"traces": ["motor.speed_rpm", "motor/mode"]}}}}"#,
        )
        .expect("a layout"),
    );
    layout.select_named("Motor");
    let model = metadata_model();
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 900.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            move |ui, layout: &mut layout::Layout| {
                paint_background(ui, ui.visuals().panel_fill);
                let connected = Default::default();
                let context = view::PropertiesContext {
                    store: &model,
                    connected: &connected,
                    plots: &NO_PLOTS,
                };
                layout.properties_ui(ui, &context);
            },
            layout,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-properties-traces");

    // the properties of a records table, with the facts a target declares under a column
    let mut layout = layout::Layout::from_saved(
        serde_json::from_str(
            r#"{"View": {"name": "Motor", "kind": {"Table": {"layout": "Records", "traces": ["motor"]}}}}"#,
        )
        .expect("a layout"),
    );
    layout.select_named("Motor");
    let model = metadata_model();
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 420.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            move |ui, layout: &mut layout::Layout| {
                paint_background(ui, ui.visuals().panel_fill);
                let connected = Default::default();
                let context = view::PropertiesContext {
                    store: &model,
                    connected: &connected,
                    plots: &NO_PLOTS,
                };
                layout.properties_ui(ui, &context);
            },
            layout,
        );
    harness.run_steps(4);
    save_both(&mut harness, "panel-properties-records-facts");

    // the status chip while a connection speaks a newer protocol
    let open: HashSet<String> = ["lab".to_owned()].into();
    let newer = vec!["lab: protocol 2 is newer than blip".to_owned()];
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(260.0, 36.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui(move |ui| {
            paint_background(ui, ui.tokens().band);
            ui.horizontal_centered(|ui| {
                let status = connections::Status::Open { problem: true };
                status_chip(ui, &open, &newer, status, Some(RATE), Shown::default());
            });
        });
    harness.run_steps(4);
    save_both(&mut harness, "chip-connections-newer");
}

/// Serves one `hello` to the first client on `port`. Returns the address. The port is
/// fixed so that the screenshot shows the same address on every render.
fn serve_hello(port: u16, hello: proto::Hello) -> String {
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("the port is free");
    let message = serde_cbor_2::to_vec(&proto::Message::Hello(hello)).expect("a Hello");
    let (go, wait) = mpsc::channel();
    go.send(()).expect("the server waits");
    std::thread::spawn(move || serve(listener, vec![message], wait));
    format!("ws://127.0.0.1:{port}/ws/outpost")
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_connections() {
    let bench = serve_hello(
        47101,
        proto::Hello {
            version: 1,
            name: Some("rig-7".to_owned()),
            clock: Some(proto::Clock::Boot),
            sender: Some("sonde 1.2".to_owned()),
        },
    );
    let lab = serve_hello(
        47102,
        proto::Hello {
            version: 2,
            name: Some("lab-pc".to_owned()),
            clock: Some(proto::Clock::Epoch),
            sender: Some("blip-outpost 0.4".to_owned()),
        },
    );
    let mut connections = connections::Connections::default();
    let mut session = Session::default();
    connections.set_saved(
        [
            ("bench", bench),
            ("lab", lab),
            ("spare", "ws://127.0.0.1:9/spare".to_owned()),
        ]
        .into_iter()
        .map(|(name, address)| connections::Connection {
            name: name.to_owned(),
            address,
        })
        .collect(),
        &mut session,
    );
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(330.0, 260.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, (connections, session): &mut (connections::Connections, Session)| {
                paint_background(ui, ui.tokens().canvas);
                session.update(0.0);
                connections.observe(session);
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(300.0);
                    connections.ui(ui, session);
                });
            },
            (connections, session),
        );
    harness.run_steps(2);
    harness.get_by_label_contains("bench").click();
    harness.run_steps(2);
    harness.get_by_label_contains("lab").click();
    harness.event(egui::Event::PointerGone);
    step_until(&mut harness, "the Hellos", |(connections, _)| {
        connections.newer().len() == 1 && connections.is_connected()
    });
    harness.run_steps(4);
    save_both(&mut harness, "popup-connections");
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_memory() {
    let small = vec![4 << 20, 8 << 20, 16 << 20];
    // the sizes of a native build, to see that they fit the popup
    let native: Vec<u64> = [1, 2, 4, 8, 16].iter().map(|gib| gib << 30).collect();
    for (samples, open, name, width, limit, sizes) in [
        (100_000, false, "memory-gauge", 340.0, 8 << 20, &small),
        (
            2_000_000,
            true,
            "memory-gauge-dropped",
            340.0,
            8 << 20,
            &small,
        ),
        (100_000, false, "memory-gauge-narrow", 90.0, 8 << 20, &small),
        (100_000, true, "memory-gauge-sizes", 340.0, 4 << 30, &native),
    ] {
        let sizes = sizes.clone();
        let mut session = Session::recording_from_start();
        session.store.set_memory_limit(limit);
        for i in 0..samples {
            session
                .inbox("a", 0.0)
                .message(&proto::Message::Sample(proto::Sample {
                    timestamp: i * 1_000_000,
                    path: "rpm".to_owned(),
                    value: proto::Data::Uint(1),
                }));
        }
        let size = if open {
            egui::vec2(width, 230.0)
        } else {
            egui::vec2(width, 36.0)
        };
        let mut harness = Harness::builder()
            .with_context_setup(blip_kit::widgets::theme::install)
            .with_size(size)
            .with_pixels_per_point(PIXELS_PER_POINT)
            .wgpu()
            .build_ui_state(
                move |ui, session: &mut Session| {
                    paint_background(ui, ui.tokens().band);
                    let layout = egui::Layout::right_to_left(egui::Align::Min);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 32.0),
                        layout,
                        |ui| {
                            blip_kit::widgets::memory::gauge(ui, &session.store, &sizes);
                        },
                    );
                },
                session,
            );
        harness.run_steps(2);
        if open {
            harness.get_by_label("Memory").click();
            harness.event(egui::Event::PointerGone);
        }
        harness.run_steps(4);
        save_both(&mut harness, name);
    }
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_memory_toast() {
    // a recording larger than the limit, opened: the toast says from when it shows
    let mut recorded = Session::recording_from_start();
    for i in 0..200_000u64 {
        let sample = proto::Message::Sample(proto::Sample {
            timestamp: i * 1_000_000,
            path: "rpm".to_owned(),
            value: proto::Data::Uint(1),
        });
        recorded.inbox("a", 0.0).message(&sample);
    }
    let mut app = App::default();
    app.set_memory_limit(1 << 18);
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    app.open_all(file).expect("the recording opens");
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(480.0, 140.0))
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui_state(
            |ui, app: &mut App| {
                paint_background(ui, ui.visuals().panel_fill);
                app.toasts.ui(ui.ctx(), ui.max_rect(), None);
            },
            app,
        );
    harness.run_steps(4);
    save_both(&mut harness, "memory-toast");
}

/// The columns of the state gallery.
const STATES: [&str; 6] = [
    "At rest", "Hovered", "Pressed", "Selected", "Focused", "Disabled",
];
const HOVERED: usize = 1;
const PRESSED: usize = 2;
const SELECTED: usize = 3;
const FOCUSED: usize = 4;
const DISABLED: usize = 5;
/// The rows of the state gallery.
const CONTROLS: [&str; 9] = [
    "Button",
    "Toggle",
    "Combo box",
    "Number",
    "Text",
    "Search",
    "Checkbox",
    "Segmented",
    "Slider",
];
/// The controls with a chosen look.
const CHOSEN: [usize; 4] = [0, 1, 5, 6];
/// The segmented track, which takes no focus of its own.
const SEGMENTED: usize = 7;

/// The fill of a surface in a theme.
type Surface = fn(&egui::Visuals) -> egui::Color32;

/// The state gallery on the surface it paints, with the control that has the focus and
/// the rects of the controls by row and column.
struct Gallery {
    surface: Surface,
    focus: Option<usize>,
    rects: std::collections::HashMap<(usize, usize), egui::Rect>,
}

/// The control of `row`, `chosen` and with the focus if `focus`.
fn gallery_control(ui: &mut egui::Ui, row: usize, chosen: bool, focus: bool) -> egui::Response {
    use egui_phosphor::regular::ARROW_LINE_DOWN;
    use view::trace_selection::{Scope, request_search_focus, search_ui};
    let response = match row {
        0 => ui.add(egui::Button::new("Apply").selected(chosen)),
        1 => ui.add(theme::icon_button(ARROW_LINE_DOWN).selected(chosen)),
        2 => {
            let combo = egui::ComboBox::from_id_salt(ui.next_auto_id()).selected_text("Mean");
            combo.show_ui(ui, |_| {}).response
        }
        3 => ui.add(egui::DragValue::new(&mut 1.5)),
        4 => ui.add(theme::field(ui.visuals(), &mut "Text".to_owned())),
        5 => {
            if focus {
                request_search_focus(ui.ctx());
            }
            let mut scope = if chosen { Scope::Checked } else { Scope::All };
            let search = |ui: &mut egui::Ui| {
                search_ui(ui, &mut String::new(), &mut scope, Some("Plot"));
            };
            return ui.scope(search).response;
        }
        6 => ui.checkbox(&mut chosen.clone(), "Show"),
        SEGMENTED => {
            let options = [(0, "Off"), (1, "Mean"), (2, "Both")];
            ui.scope(|ui| theme::segmented(ui, &mut 0, &options))
                .response
        }
        _ => ui.add(egui::Slider::new(&mut 0.4, 0.0..=1.0).show_value(false)),
    };
    let response = response.accessible_name(CONTROLS[row]);
    if focus {
        response.request_focus();
    }
    response
}

/// Each control of the gallery in each state that applies to it.
fn gallery_ui(ui: &mut egui::Ui, gallery: &mut Gallery) {
    paint_background(ui, (gallery.surface)(ui.visuals()));
    // the focused text fields show their cursor in every render
    ui.visuals_mut().text_cursor.blink = false;
    let grid = egui::Grid::new("states").spacing(egui::vec2(theme::COLUMN_GAP, theme::GAP));
    let frame = egui::Frame::NONE.inner_margin(theme::PADDING);
    frame.show(ui, |ui| {
        grid.show(ui, |ui| {
            ui.label("");
            for state in STATES {
                ui.weak(state);
            }
            ui.end_row();
            for (row, control) in CONTROLS.into_iter().enumerate() {
                ui.label(control);
                for column in 0..STATES.len() {
                    if (column == SELECTED && !CHOSEN.contains(&row))
                        || (column == FOCUSED && row == SEGMENTED)
                    {
                        ui.label("");
                        continue;
                    }
                    let focus = column == FOCUSED && gallery.focus == Some(row);
                    let control =
                        |ui: &mut egui::Ui| gallery_control(ui, row, column == SELECTED, focus);
                    let size = egui::vec2(150.0, theme::CONTROL_HEIGHT);
                    let cell = |ui: &mut egui::Ui| ui.allocate_ui(size, control).inner;
                    let response = ui.add_enabled_ui(column != DISABLED, cell).inner;
                    gallery.rects.insert((row, column), response.rect);
                }
                ui.end_row();
            }
        });
    });
}

/// Renders the gallery: the controls at rest, then each control hovered, pressed and
/// focused, pasted over its place.
fn render_gallery(harness: &mut Harness<'_, Gallery>) -> image::RgbaImage {
    let away = egui::pos2(1.0, 1.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let mut image = render(harness);
    for row in 0..CONTROLS.len() {
        for column in [HOVERED, PRESSED, FOCUSED] {
            let Some(&rect) = harness.state().rects.get(&(row, column)) else {
                continue;
            };
            // on a segment that is not chosen
            let x = if row == SEGMENTED { 5.0 / 6.0 } else { 0.5 };
            let pos = rect.lerp_inside(egui::vec2(x, 0.5));
            match column {
                HOVERED => harness.event(egui::Event::PointerMoved(pos)),
                PRESSED => {
                    harness.event(egui::Event::PointerMoved(pos));
                    harness.event(button(pos, true));
                }
                _ => harness.state_mut().focus = Some(row),
            }
            harness.run_steps(2);
            let shot = render(harness);
            // with the ring of the focus around it
            let [x, y, width, height] = {
                let rect = rect.expand(4.0) * PIXELS_PER_POINT;
                [rect.min.x, rect.min.y, rect.width(), rect.height()].map(|v| v as u32)
            };
            let cell = image::imageops::crop_imm(&shot, x, y, width, height).to_image();
            image::imageops::replace(&mut image, &cell, x.into(), y.into());
            // back at rest, released away from the control so that it is not clicked
            harness.state_mut().focus = None;
            harness.ctx.memory_mut(|memory| {
                if let Some(id) = memory.focused() {
                    memory.surrender_focus(id);
                }
            });
            harness.event(egui::Event::PointerMoved(away));
            harness.event(button(away, false));
            harness.event(egui::Event::PointerGone);
            harness.run_steps(2);
        }
    }
    image
}

#[test]
#[ignore = "renders the screenshots of the documentation, see the module"]
fn screenshots_states() {
    let surfaces: [(&str, Surface); 3] = [
        ("canvas", |visuals| visuals.tokens().canvas),
        ("panel", |visuals| visuals.panel_fill),
        ("card", |visuals| visuals.tokens().card),
    ];
    for (name, surface) in surfaces {
        let gallery = Gallery {
            surface,
            focus: None,
            rects: Default::default(),
        };
        let mut harness = Harness::builder()
            .with_context_setup(theme::install)
            .with_size(egui::vec2(1080.0, 350.0))
            .with_pixels_per_point(PIXELS_PER_POINT)
            .wgpu()
            .build_ui_state(gallery_ui, gallery);
        save_both_with(&mut harness, &format!("states-{name}"), render_gallery);
    }
}
