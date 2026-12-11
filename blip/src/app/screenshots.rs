//! The snapshot suite: renders the screenshots of the documentation from a fixed
//! recording and preset, in the light and the dark theme, with wgpu, and compares each
//! with its reference in `doc/source/screenshots`, `name.png` and `name-dark.png`, by the
//! defaults of `egui_kittest`. `./check.sh` and CI run it, `doc/shots.sh` lists and
//! updates what differs:
//!
//! ```text
//! TZ=UTC cargo test --quiet --release --workspace --all-targets --all-features -- --ignored app::screenshots
//! ```
//!
//! Times show in the local time zone, so the suite asserts `TZ=UTC`. `egui_kittest`
//! picks a software renderer when it finds one, and the references are rendered with
//! lavapipe: `vulkan-swrast` on Arch, `mesa-vulkan-drivers` on Debian and Ubuntu.
//!
//! The recording `tests/data/demo.blip` is 30 s of the outpost's simulator while a
//! script invoked some of its actions, the preset `tests/data/demo-presets.json`
//! shows it; both can also be opened in blip. The window is rendered connected to a
//! WebSocket server in the test that sends the recording, on port 3000 where blip
//! looks for an outpost by default (or another port while an outpost runs there); the
//! views and panels are rendered on their own.

use super::view::{NO_PLOTS, View, ViewContext};
use super::*;
use blip_kit::widgets::testing::{ViewState, harness_builder, hover_tooltip, view_ui};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, HarnessBuilder, SnapshotOptions, try_image_snapshot_options};
use model::testing::{FakeTarget, block, frame, hello, record, sample};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

const RECORDING: &[u8] = include_bytes!("../../tests/data/demo.blip");
const PRESETS: &[u8] = include_bytes!("../../tests/data/demo-presets.json");
/// Where the references are.
const REFERENCES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../doc/source/screenshots");

/// Pixels per point of the screenshots, for sharp images on high density screens.
const PIXELS_PER_POINT: f32 = 2.0;
/// The size of the window in points.
const WINDOW: egui::Vec2 = egui::vec2(1440.0, 900.0);
/// The size of a view on its own in points.
const VIEW: egui::Vec2 = egui::vec2(720.0, 380.0);
/// The messages per second the menu bar shows, about those of the simulator.
const RATE: f64 = 312.0;

#[test]
#[ignore = "needs a software renderer and TZ=UTC, see the module"]
fn shots() {
    assert_eq!(
        std::env::var("TZ").as_deref(),
        Ok("UTC"),
        "the shots show times in UTC: run them with TZ=UTC, as ./check.sh and doc/shots.sh do"
    );
    let mut shots = Shots::default();
    window_shots(&mut shots);
    band_shots(&mut shots);
    view_shots(&mut shots);
    layout_shots(&mut shots);
    panel_shots(&mut shots);
    connection_shots(&mut shots);
    memory_shots(&mut shots);
    state_shots(&mut shots);

    for entry in std::fs::read_dir(REFERENCES).expect("the references can be listed") {
        let file = entry.expect("a reference").file_name();
        let file = file.to_string_lossy();
        // the .new, .diff and .old files of egui_kittest have a second dot
        if let Some(name) = file.strip_suffix(".png")
            && !name.contains('.')
            && !shots.names.contains(name)
        {
            shots.failures.push(format!("gone: {file}"));
        }
    }
    assert!(
        shots.failures.is_empty(),
        "{} failures, doc/shots.sh shows them:\n{}",
        shots.failures.len(),
        shots.failures.join("\n")
    );
}

/// The names of the shots checked so far and what failed.
#[derive(Default)]
struct Shots {
    names: HashSet<String>,
    failures: Vec<String>,
}

impl Shots {
    /// Checks the harness in the light and the dark theme against `name.png` and
    /// `name-dark.png`.
    fn check<State>(&mut self, harness: &mut Harness<'_, State>, name: &str) {
        self.check_with(harness, name, render);
    }

    /// [`Self::check`] with the image that `render` makes of the harness.
    fn check_with<State>(
        &mut self,
        harness: &mut Harness<'_, State>,
        name: &str,
        render: impl Fn(&mut Harness<'_, State>) -> image::RgbaImage,
    ) {
        // these references were rendered with another driver than lavapipe, which differs
        // in anti-aliased pixels: up to 21 in a shot, window
        const OTHER_DRIVER: [&str; 4] = [
            "window",
            "layout-nested-tabs",
            "view-distribution-boxes-edges",
            "view-distribution-box-tooltip",
        ];
        let failed = if OTHER_DRIVER.contains(&name) { 50 } else { 0 };
        let options =
            (SnapshotOptions::default().output_path(REFERENCES)).max_failed_pixels(failed);
        for (theme, suffix) in [(egui::Theme::Light, ""), (egui::Theme::Dark, "-dark")] {
            harness.ctx.set_theme(theme);
            harness.run_steps(4);
            let image = render(harness);
            let name = format!("{name}{suffix}");
            if image.pixels().all(|pixel| pixel == image.get_pixel(0, 0)) {
                self.failures.push(format!("blank: {name}.png"));
            }
            if let Err(error) = try_image_snapshot_options(&image, &name, &options) {
                self.failures.push(error.to_string());
            }
            self.names.insert(name);
        }
    }
}

fn render<State>(harness: &mut Harness<'_, State>) -> image::RgbaImage {
    (harness.render()).expect("rendering with wgpu works, see the module")
}

/// A harness `size` points large, in the theme of blip, rendered with wgpu, in steps of
/// 1/4 s, as the references were rendered.
fn builder<State>(size: egui::Vec2) -> HarnessBuilder<State> {
    harness_builder(size)
        .with_step_dt(1.0 / 4.0)
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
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

/// What a target says about its mode trace: `description` and the labels of the modes.
fn mode_metadata(description: &str) -> proto::Message {
    proto::Message::TraceMetadata(proto::TraceMetadata {
        path: "motor/mode".to_owned(),
        description: description.to_owned(),
        labels: [(0, "Idle"), (1, "Ramp"), (2, "Run"), (3, "Fault")]
            .into_iter()
            .map(|(number, label)| (number, label.to_owned()))
            .collect(),
        ..Default::default()
    })
}

/// What a target says about the trace at `path`: its unit, description and expected
/// range.
fn metadata(
    path: &str,
    unit: &str,
    description: &str,
    range: Option<(f64, f64)>,
) -> proto::Message {
    proto::Message::TraceMetadata(proto::TraceMetadata {
        path: path.to_owned(),
        unit: unit.to_owned(),
        description: description.to_owned(),
        range: range.map(|(min, max)| proto::ExpectedRange { min, max }),
        ..Default::default()
    })
}

/// The demo model with what targets say about two traces: the unit, description and
/// expected range of the motor speed, and the description and labels of a mode trace,
/// which has a sample every 2 s.
fn metadata_model() -> model::MemoryStore {
    let mut model = demo_model();
    let speed = "Speed of the motor shaft, measured by the encoder";
    send(
        &mut model,
        &metadata("motor.speed_rpm", "rpm", speed, Some((0.0, 3000.0))),
    );
    send(
        &mut model,
        &mode_metadata("Operating mode of the motor controller"),
    );
    let (oldest, newest) = model.time_span().expect("the recording has data");
    let period = 2_000_000_000;
    let values = (0..=(newest - oldest) / period)
        .map(|i| proto::Data::Uint([0, 1, 2, 2, 2, 2, 1, 0, 3, 0][i as usize % 10]))
        .collect();
    send(
        &mut model,
        &proto::Message::Samples(block(
            "motor/mode",
            values,
            proto::SampleTimes::Period {
                timestamp: oldest,
                period,
            },
        )),
    );
    model
}

/// The metadata model with a long description of the mode trace, which wraps in a
/// tooltip.
fn long_description_model() -> model::MemoryStore {
    let mut model = metadata_model();
    let description = "Operating mode of the motor controller: it idles until enabled, \
                       ramps the speed up to the setpoint, runs there, and drops into \
                       fault when the current limit trips";
    send(&mut model, &mode_metadata(description));
    model
}

/// The demo model with the metadata of `motor/current`, a trace the target declared
/// that has no samples.
fn declared_model() -> model::MemoryStore {
    let mut model = demo_model();
    let current = "Current of the motor winding";
    send(
        &mut model,
        &metadata("motor/current", "A", current, Some((0.0, 10.0))),
    );
    model
}

fn demo_layout() -> layout::Layout {
    let mut presets = presets::read("demo-presets.json", PRESETS).expect("the demo presets read");
    layout::Layout::from_saved(presets.remove(0).layout)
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

fn window_shots(shots: &mut Shots) {
    // verifies REQ_APP_SF_CLICK_FILLS, REQ_APP_SF_NO_LINES
    // verifies REQ_MEM_CHIP
    let messages = messages();
    let total = messages.len();
    // where blip looks for an outpost by default, or a free port while an outpost holds
    // it; the window does not show the port. Once `go` sends, the client gets the
    // messages in batches, as an outpost passing on a target's batches would.
    let (go, wait) = mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let batches: Vec<Vec<u8>> = messages.chunks(100).map(<[_]>::concat).collect();
    let send = FakeTarget::frames(&batches, false);
    let address = FakeTarget::serve("127.0.0.1:3000/ws/outpost", move |socket| {
        wait.lock().unwrap().recv().ok();
        send(socket);
    })
    .url;

    let mut harness = builder(WINDOW).build_eframe(|cc| App::new(cc, Start::default()));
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
    shots.check(&mut harness, "window");

    let app = harness.state_mut();
    app.layout.select_named("Sensors");
    app.layout.select_named("Robot");
    harness.run_steps(4);
    shots.check(&mut harness, "window-sensors");
}

/// The menu band with File hovered, pressed and open.
fn band_shots(shots: &mut Shots) {
    // verifies REQ_APP_HL_STATES
    for (name, height) in [
        ("band-menu-hover", 40.0),
        ("band-menu-pressed", 40.0),
        ("band-menu-open", 200.0),
    ] {
        // short steps: a press held longer than a click is a drag, which shows no press
        let builder = builder(egui::vec2(720.0, height)).with_step_dt(1.0 / 60.0);
        let mut harness = builder.build_ui_state(
            |ui, app: &mut App| {
                paint_background(ui, ui.tokens().canvas);
                // as wide as the screen, as in the app, not within the harness' margin
                let screen = egui::UiBuilder::new().max_rect(ui.ctx().content_rect());
                ui.scope_builder(screen, |ui| {
                    let margin = egui::Margin::symmetric(theme::PADDING as i8, theme::GAP as i8);
                    let band = egui::Frame::NONE
                        .fill(ui.tokens().band)
                        .inner_margin(margin);
                    band.show(ui, |ui| app.menu_ui(ui));
                });
            },
            App::default(),
        );
        harness.run_steps(2);
        let file = harness.get_by_label("File").rect().center();
        harness.event(egui::Event::PointerMoved(file));
        harness.run_steps(2);
        match name {
            "band-menu-hover" => {}
            "band-menu-pressed" => harness.event(egui::Event::PointerButton {
                pos: file,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }),
            _ => {
                harness.get_by_label("File").click();
                harness.run_steps(2);
                harness.event(egui::Event::PointerGone);
            }
        }
        harness.run_steps(4);
        shots.check(&mut harness, name);
    }
}

/// Renders the view of `json`, the saved form of a view, on its own, with the last 20 s
/// of `model` and the cursor 6 s before its end, after `act` acted on the harness.
fn view_shot(
    shots: &mut Shots,
    name: &str,
    model: model::MemoryStore,
    json: &str,
    act: impl FnOnce(&mut Harness<'_, ViewState<View>>),
) {
    let view = serde_json::from_str(json).expect("a view");
    let mut shot = ViewState::new(view, model);
    shot.time.fit(&shot.model);
    let latest = shot.time.latest().expect("the recording has data");
    shot.time.pan_zoom(latest - 20.0, latest);
    shot.time.set_cursor(latest - 6.0);
    // the actions of the recording, which has no connection names, are connected
    shot.invoker.connected.insert(String::new());
    shot.invoker.recording = true;

    let mut harness = builder(VIEW).build_ui_state(
        |ui, shot: &mut ViewState<View>| {
            let tokens = ui.tokens();
            // the canvas behind the card, as in the app
            paint_background(ui, tokens.canvas);
            egui::Frame::NONE
                .fill(tokens.card)
                .corner_radius(4)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    view_ui(ui, shot, false);
                });
        },
        shot,
    );
    harness.run_steps(4);
    act(&mut harness);
    shots.check(&mut harness, name);
}

fn view_shots(shots: &mut Shots) {
    // verifies REQ_LIB_QUERY_VIEWS_SAME, REQ_META_PROPS, REQ_VIS_DIST_BOX, REQ_VIS_DIST_SHOW
    // verifies REQ_VIS_HIST, REQ_VIS_HIST_MARKERS, REQ_VIS_HIST_ORIENT, REQ_VIS_TOOLTIP
    // verifies REQ_VIS_HIST_HOVER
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
        view_shot(shots, name, demo_model(), json, |_| {});
    }

    let centre = Some(VIEW.to_pos2() * 0.5);
    let views: [(_, fn() -> model::MemoryStore, _, _); 11] = [
        // bands that write the labels a target declares
        (
            "view-states-labels",
            metadata_model,
            r#"{"name": "Motor", "kind": {"States": {"traces": ["motor.state", "motor/mode"]}}}"#,
            None,
        ),
        // the tooltip over the lower band row: the label, the number faint, and the
        // description of the trace
        (
            "view-states-labels-tooltip",
            metadata_model,
            r#"{"name": "Motor", "kind": {"States": {"traces": ["motor.state", "motor/mode"]}}}"#,
            Some(egui::pos2(360.0, 270.0)),
        ),
        // the plot of a labelled trace: the tooltip writes the label, the number faint,
        // and the description wrapped
        (
            "view-plot-labels-tooltip",
            long_description_model,
            r#"{"name": "Motor", "kind": {"Plot": {"traces": ["motor.speed_rpm", "motor/mode"]}}}"#,
            Some(egui::pos2(345.0, 345.0)),
        ),
        // label cells in the table
        (
            "view-table-labels",
            metadata_model,
            r#"{"name": "Values", "kind": {"Table": {"traces": ["motor.speed_rpm", "motor.state", "motor/mode"]}}}"#,
            None,
        ),
        // a plot of a declared trace without samples: its legend and its expected range
        (
            "view-plot-declared",
            declared_model,
            r#"{"name": "Motor", "kind": {"Plot": {"traces": ["motor/current"]}}}"#,
            None,
        ),
        // a table with a declared trace, marked as in the tree
        (
            "view-table-declared",
            declared_model,
            r#"{"name": "Values", "kind": {"Table": {"traces": ["motor.speed_rpm", "motor.state", "motor/current"]}}}"#,
            None,
        ),
        // boxes of loop timings at their edge cases: many outliers, a long name, no
        // samples in the window, all samples equal, and a fixed value range that one box
        // lies beyond and one whisker is cut at
        (
            "view-distribution-boxes-edges",
            timing_model,
            r#"{"name": "Loop timing", "kind": {"Distribution": {"traces": ["loop/period", "motor/current_controller_integrator_feedback_period_measured", "sensor/sample_period", "timer/fixed_tick", "comms/poll_period", "adc/conversion"], "show": "Boxes", "range": [900.0, 1100.0]}}}"#,
            None,
        ),
        // the tooltip of the middle one of three boxes, under the pointer
        (
            "view-distribution-box-tooltip",
            timing_model,
            r#"{"name": "Loop timing", "kind": {"Distribution": {"traces": ["adc/conversion", "loop/period", "motor/current_controller_integrator_feedback_period_measured"], "show": "Boxes"}}}"#,
            centre,
        ),
        // the tooltip of a bin at the right edge: as wide as its texts, the names, shares
        // and counts of each row lined up
        (
            "view-distribution-tooltip-edge",
            demo_model,
            r#"{"name": "Pose spread", "kind": {"Distribution": {"traces": ["robot/pose.x", "robot/pose.y"]}}}"#,
            Some(egui::pos2(660.0, 250.0)),
        ),
        // the tooltip of a plot and of a heatmap cell, under the pointer
        (
            "view-plot-tooltip",
            demo_model,
            r#"{"name": "Pose", "kind": {"Plot": {"traces": ["robot/pose.x", "robot/pose.y", "robot/pose.heading"]}}}"#,
            centre,
        ),
        (
            "view-heatmap-grid-tooltip",
            demo_model,
            r#"{"name": "Thermal", "kind": {"Heatmap": {"traces": ["thermal/frame"]}}}"#,
            centre,
        ),
    ];
    for (name, model, json, hover) in views {
        view_shot(shots, name, model(), json, |harness| {
            if let Some(at) = hover {
                hover_tooltip(harness, at);
            }
        });
    }

    // a grid large enough that its cells, at least 40 points wide, write their values
    view_shot(
        shots,
        "view-heatmap-grid-large",
        demo_model(),
        r#"{"name": "Thermal", "kind": {"Heatmap": {"traces": ["thermal/frame"]}}}"#,
        |harness| {
            harness.set_size(egui::vec2(720.0, 480.0));
        },
    );

    // the filter of the path column, open, with records at several paths
    let mut model = demo_model();
    let (_, newest) = model.time_span().expect("the recording has data");
    for (seconds, path, level, message) in [
        (9, "log/imu", 3, "accelerometer saturated on z"),
        (7, "log/motor/left", 2, "speed limit reached"),
        (4, "log/motor/right", 4, "overcurrent 4.2 A"),
    ] {
        let record = record(newest - seconds * 1_000_000_000, path, level, message);
        send(&mut model, &record);
    }
    view_shot(
        shots,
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

/// The paths of the loop timings of [`timing_model`].
const TIMINGS: [&str; 6] = [
    "loop/period",
    "motor/current_controller_integrator_feedback_period_measured",
    "sensor/sample_period",
    "timer/fixed_tick",
    "comms/poll_period",
    "adc/conversion",
];

/// A model of 30 s of loop timings in µs at 100 Hz, made up for the edge cases of the
/// boxes, see [`view_shots`].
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
    model_at_100_hz(TIMINGS, "µs", |index| {
        let seconds = f64::from(index) * 0.01;
        // jitter with a spike in every tenth sample, early or late
        let spike = if index % 10 == 3 {
            let size = 35.0 + 55.0 * (f64::from(index % 70) / 70.0);
            if index % 20 == 3 { size } else { -size }
        } else {
            0.0
        };
        // by TIMINGS: the spikes, a long name, only in the first 5 s (before the shown
        // window), all equal, beyond the value range and the lower whisker below it
        [
            Some(1003.7 + normal(4.0) + spike),
            Some(1024.3 + normal(12.0)),
            (seconds < 5.0).then(|| 997.0 + normal(3.0)),
            Some(987.0),
            Some(1183.0 + normal(9.0)),
            Some(945.6 + normal(30.0)),
        ]
    })
}

/// A model of 30 s of the traces at `paths` in `unit` at 100 Hz, with the values that
/// `values` gives for the index of a sample; a trace has no sample where it gives `None`.
fn model_at_100_hz<const N: usize>(
    paths: [&str; N],
    unit: &str,
    mut values: impl FnMut(u32) -> [Option<f64>; N],
) -> model::MemoryStore {
    let mut model = model::MemoryStore::default();
    for index in 0..3000 {
        for (path, value) in paths.into_iter().zip(values(index)) {
            let Some(value) = value else { continue };
            model.traces.append(&proto::Sample {
                timestamp: u64::from(index) * 10_000_000,
                path: path.to_owned(),
                value: proto::Data::Float(value),
            });
        }
    }
    for path in paths {
        send(&mut model, &metadata(path, unit, "", None));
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
/// last 20 s of `model` and the cursor 6 s before its end, after `act` acted on the
/// harness.
fn layout_shot(
    shots: &mut Shots,
    name: &str,
    size: egui::Vec2,
    model: model::MemoryStore,
    json: &str,
    act: impl FnOnce(&mut Harness<'_, LayoutShot>),
) {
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
    let mut harness = builder(size).build_ui_state(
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
    act(&mut harness);
    shots.check(&mut harness, name);
}

fn layout_shots(shots: &mut Shots) {
    // verifies REQ_APP_HL_CHOSEN, REQ_APP_HL_STATES, REQ_APP_SF_CLICK_FILLS
    // verifies REQ_APP_SF_NO_LINES, REQ_LAY_CARD, REQ_LAY_DROP_PREVIEW, REQ_LAY_NEST
    // verifies REQ_VIS_DIST_BOX, REQ_VIS_DIST_SHOW, REQ_VIS_HIST, REQ_VIS_HIST_MARKERS
    // verifies REQ_VIS_HIST_ORIENT, REQ_VIS_LEGEND
    let size = egui::vec2(1000.0, 380.0);
    // a sideways distribution linked to the plot beside it, view 0, showing its traces,
    // as bars and as boxes
    for (name, show) in [
        ("view-distribution-sideways", "Bars"),
        ("view-distribution-boxes-sideways", "Boxes"),
    ] {
        layout_shot(
            shots,
            name,
            size,
            demo_model(),
            &linked_distribution(show),
            |_| {},
        );
    }
    // a plot beside a group of two tabs of a view each, which lie in one card with their
    // tab row, the plot unselected and selected
    layout_shot(
        shots,
        "layout-nested-tabs",
        size,
        demo_model(),
        NESTED_TABS,
        |_| {},
    );
    let select = |harness: &mut Harness<'_, LayoutShot>| {
        harness.state_mut().layout.select_named("Acceleration");
    };
    layout_shot(
        shots,
        "layout-selected",
        size,
        demo_model(),
        NESTED_TABS,
        select,
    );
    // the plot dragged by its title and held over the right half of the view beside it:
    // only where it would land is outlined, the plot is veiled
    let drag = |harness: &mut Harness<'_, LayoutShot>| {
        let from = harness.get_by_label("Acceleration").rect().center();
        let to = egui::pos2(900.0, 240.0);
        harness.hover_at(from);
        harness.run();
        harness.drag_at(from);
        for step in 1..=5 {
            harness.run();
            harness.hover_at(from + (to - from) * step as f32 / 5.0);
        }
        harness.run();
    };
    layout_shot(shots, "layout-drop", size, demo_model(), NESTED_TABS, drag);
    // a group of two tabs in the open tab of another, a further tab row in its card
    let size = egui::vec2(720.0, 380.0);
    layout_shot(
        shots,
        "layout-tab-group-in-tab",
        size,
        demo_model(),
        TAB_GROUP_IN_TAB,
        |_| {},
    );

    // the view picker of an empty tab under the pointer, as buttons and as icons
    let heatmap = view::ViewType::Heatmap;
    for (name, size, label) in [
        ("layout-picker", size, heatmap.name()),
        (
            "layout-picker-icons",
            egui::vec2(320.0, 180.0),
            heatmap.icon(),
        ),
    ] {
        let hover = |harness: &mut Harness<'_, LayoutShot>| harness.get_by_label(label).hover();
        layout_shot(shots, name, size, demo_model(), EMPTY_TAB, hover);
    }

    // boxes upright and sideways too narrow for the names of their rows, which are cut;
    // and the title legend of a narrow distribution, which cuts the names
    let boxes = |orientation| {
        format!(
            r#"{{"View": {{"name": "{orientation}", "kind": {{"Distribution": {{"traces": ["{}", "{}"], "show": "Boxes", "orientation": "{orientation}"}}}}}}}}"#,
            JOINTS[0], JOINTS[1]
        )
    };
    let narrow = format!(
        r#"{{"Group": {{"name": "Joints", "kind": "Horizontal", "children": [{}, {}]}}}}"#,
        boxes("Upright"),
        boxes("Sideways")
    );
    let size = egui::vec2(640.0, 240.0);
    layout_shot(
        shots,
        "view-distribution-boxes-narrow",
        size,
        joint_model(),
        &narrow,
        |_| {},
    );
    let legend = format!(
        r#"{{"Group": {{"name": "Joints", "kind": "Horizontal", "shares": [1.5, 1.0], "children": [
            {{"View": {{"name": "Errors", "kind": {{"Plot": {{"traces": ["{0}", "{1}"]}}}}}}}},
            {{"View": {{"name": "Spread", "kind": {{"Distribution": {{"traces": ["{0}", "{1}"]}}}}}}}}
        ]}}}}"#,
        JOINTS[0], JOINTS[1]
    );
    layout_shot(
        shots,
        "view-distribution-legend-cut",
        size,
        joint_model(),
        &legend,
        |_| {},
    );
}

/// The saved form of a layout of the group of tabs "Inner", holding a plot and a log
/// view, as the open tab of the group of tabs "Overview", the open tab of "Pages".
const TAB_GROUP_IN_TAB: &str = r#"{"Group": {"name": "Pages", "kind": "Tabs", "active": 0, "children": [
  {"Group": {"name": "Overview", "kind": "Tabs", "active": 0, "children": [
    {"Group": {"name": "Inner", "kind": "Tabs", "active": 0, "children": [
      {"Group": {"name": "Speed", "kind": "Vertical", "children": [
        {"View": {"name": "Motor speed", "kind": {"Plot": {"traces": ["motor.speed_rpm"]}}}}
      ]}},
      {"Group": {"name": "Log", "kind": "Vertical", "children": [
        {"View": {"name": "Log", "kind": {"Logs": {}}, "wildcards": [""]}}
      ]}}
    ]}},
    {"Group": {"name": "Values", "kind": "Vertical", "children": [
      {"View": {"name": "Values", "kind": {"Table": {"traces": ["motor.speed_rpm"]}}}}
    ]}}
  ]}}
]}}"#;

/// The saved form of a layout whose open tab is empty.
const EMPTY_TAB: &str = r#"{"Group": {"name": "Pages", "kind": "Tabs", "active": 0, "children": [
  {"Group": {"name": "Overview", "kind": "Vertical", "children": []}}
]}}"#;

/// The paths of the position errors of [`joint_model`], whose names are long.
const JOINTS: [&str; 2] = [
    "arm/joint.shoulder_position_error",
    "arm/joint.elbow_position_error",
];

/// A model of 30 s of the position errors of two joints in rad at 100 Hz.
fn joint_model() -> model::MemoryStore {
    model_at_100_hz(JOINTS, "rad", |index| {
        // slow triangles with some jitter, without floating point functions that may
        // differ by platform
        let triangle =
            |period: u32| f64::from((index % period).abs_diff(period / 2)) / f64::from(period);
        let jitter = |prime: u32| f64::from(index * prime % 11) / 11.0;
        [
            Some(0.04 * triangle(700) - 0.01 + 0.004 * jitter(37)),
            Some(0.03 * triangle(1100) - 0.005 + 0.003 * jitter(53)),
        ]
    })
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

/// The traces panel of `app`, `size` large, on the fill of the panels.
fn traces_harness(app: App, size: egui::Vec2) -> Harness<'static, App> {
    let mut harness = builder(size).build_ui_state(
        |ui, app: &mut App| {
            paint_background(ui, ui.visuals().panel_fill);
            app.traces_panel_ui(ui);
        },
        app,
    );
    harness.run_steps(4);
    harness
}

/// The bottom panel of `state`, on the fill of the panels.
fn bottom_harness(state: State) -> Harness<'static, State> {
    let mut harness = builder(egui::vec2(1200.0, 76.0)).build_ui_state(
        |ui, state: &mut State| {
            let now = ui.input(|input| input.time);
            state.time.update(&state.session.store, now);
            paint_background(ui, ui.visuals().panel_fill);
            state.bottom_ui(ui, true);
        },
        state,
    );
    harness.run_steps(4);
    harness
}

fn panel_shots(shots: &mut Shots) {
    // verifies REQ_META_PROPS, REQ_VIS_DIST_BOX, REQ_VIS_DIST_SHOW
    // the traces panel, choosing the traces of a plot
    let mut app = App::default();
    app.state.session.store = demo_model();
    app.layout = demo_layout();
    app.layout.select_named("Acceleration");
    let mut harness = traces_harness(app, egui::vec2(300.0, 520.0));
    shots.check(&mut harness, "panel-traces");
    // the search in what the view can show, with the count of the checked ones it hides
    harness.state_mut().trace_scope = view::trace_selection::Scope::Showable;
    harness.state_mut().trace_search = "gyro".to_owned();
    harness.run_steps(4);
    shots.check(&mut harness, "panel-traces-scope");
    // a search that matches nothing
    harness.state_mut().trace_search = "zzz".to_owned();
    harness.run_steps(4);
    shots.check(&mut harness, "panel-traces-empty");
    // a narrow panel, in Checked
    harness.set_size(egui::vec2(180.0, 520.0));
    harness.state_mut().trace_scope = view::trace_selection::Scope::Checked;
    harness.state_mut().trace_search.clear();
    harness.run_steps(4);
    shots.check(&mut harness, "panel-traces-narrow");
    // no view selected: a plain list
    harness.set_size(egui::vec2(300.0, 520.0));
    harness.state_mut().layout = demo_layout();
    harness.run_steps(4);
    shots.check(&mut harness, "panel-traces-no-view");

    // the traces panel of the declared model with a view selected and more traces
    // checked for it: a trace the target declared without samples, and one that is
    // neither received nor declared; a heatmap can show no declared trace before its
    // samples tell it is an array
    for (name, view, checked) in [
        (
            "panel-traces-declared",
            "Acceleration",
            &["motor/current", "motor/torque"][..],
        ),
        ("heatmap-declared", "Thermal camera", &[]),
    ] {
        let mut app = App::default();
        app.state.session.store = declared_model();
        app.layout = demo_layout();
        app.layout.select_named(view);
        let view = app.layout.selected_view_mut().expect("a selected view");
        let selection = view.selection_mut().expect("the view picks traces");
        selection
            .paths
            .extend(checked.iter().map(|path| path.to_string()));
        shots.check(&mut traces_harness(app, egui::vec2(300.0, 640.0)), name);
    }

    // the bottom panel while recording, live
    let mut state = State::default();
    state.session.store = demo_model();
    state.session.recording = true;
    state.time.update(&state.session.store, 0.0);
    let mut harness = bottom_harness(state);
    shots.check(&mut harness, "panel-time");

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
    shots.check(&mut harness, "panel-time-zoomed");

    // the bottom panel while connected, not recording and without data: Record is
    // inverted, as what arrives is dropped
    let mut state = State::default();
    state.session.invoker.connected.insert(String::new());
    shots.check(&mut bottom_harness(state), "panel-time-connected");

    // the properties of a sideways distribution showing boxes, linked to a plot; of a
    // plot of traces the target describes; and of a records table, with the facts a
    // target declares under a column
    let plot = r#"{"View": {"name": "Motor", "kind": {"Plot": {"traces": ["motor.speed_rpm", "motor/mode"]}}}}"#;
    let records = r#"{"View": {"name": "Motor", "kind": {"Table": {"layout": "Records", "traces": ["motor"]}}}}"#;
    for (name, height, model, json, selected) in [
        (
            "panel-properties-distribution",
            560.0,
            demo_model(),
            linked_distribution("Boxes"),
            "Speed spread",
        ),
        (
            "panel-properties-traces",
            900.0,
            metadata_model(),
            plot.to_owned(),
            "Motor",
        ),
        (
            "panel-properties-records-facts",
            420.0,
            metadata_model(),
            records.to_owned(),
            "Motor",
        ),
    ] {
        let mut layout = layout::Layout::from_saved(serde_json::from_str(&json).expect("a layout"));
        layout.select_named(selected);
        let mut harness = builder(egui::vec2(300.0, height)).build_ui_state(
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
        shots.check(&mut harness, name);
    }

    // the status chip while a connection speaks a newer protocol
    let open: HashSet<String> = ["lab".to_owned()].into();
    let newer = vec!["lab: protocol 2 is newer than blip".to_owned()];
    let mut harness = builder(egui::vec2(260.0, 36.0)).build_ui(move |ui| {
        paint_background(ui, ui.tokens().band);
        ui.horizontal_centered(|ui| {
            let status = connections::Status::Open { problem: true };
            status_chip(ui, &open, &newer, status, Some(RATE), Shown::default());
        });
    });
    harness.run_steps(4);
    shots.check(&mut harness, "chip-connections-newer");
}

fn connection_shots(shots: &mut Shots) {
    // verifies REQ_CONN_HELLO_SHOW
    // each serves a Hello at once, on a fixed port: the popup shows the address
    let hello = |port, version, name: &str, clock, sender: &str| {
        let hello = proto::Message::Hello(proto::Hello {
            sender: Some(sender.to_owned()),
            ..hello(version, Some(name), Some(clock))
        });
        let address = format!("127.0.0.1:{port}/ws/outpost");
        FakeTarget::serve(&address, FakeTarget::frames(&[frame(&hello)], false)).url
    };
    let bench = hello(47101, 1, "rig-7", proto::Clock::Boot, "sonde 1.2");
    let lab = hello(47102, 2, "lab-pc", proto::Clock::Epoch, "blip-outpost 0.4");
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
    let mut harness = builder(egui::vec2(330.0, 260.0)).build_ui_state(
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
    shots.check(&mut harness, "popup-connections");
}

fn memory_shots(shots: &mut Shots) {
    // a limit and the sizes the popup offers: small ones, and those of a native build,
    // to see that they fit the popup
    let small: (u64, Vec<u64>) = (8 << 20, vec![4 << 20, 8 << 20, 16 << 20]);
    let native = (4 << 30, [1, 2, 4, 8, 16].map(|gib| gib << 30).to_vec());
    #[derive(PartialEq)]
    enum Chip {
        Resting,
        Hovered,
        Open,
    }
    use Chip::*;
    for (name, chip, samples, width, (limit, sizes)) in [
        ("memory-gauge", Resting, 100_000, 340.0, &small),
        ("memory-gauge-hover", Hovered, 100_000, 340.0, &small),
        ("memory-gauge-dropped", Open, 2_000_000, 340.0, &small),
        ("memory-gauge-narrow", Resting, 100_000, 90.0, &small),
        ("memory-gauge-sizes", Open, 100_000, 340.0, &native),
        // less than a pixel of the bar in use: no fill
        ("memory-gauge-empty", Resting, 100_000, 340.0, &native),
    ] {
        let sizes = sizes.clone();
        let mut session = Session::recording_from_start();
        session.store.set_memory_limit(*limit);
        for i in 0..samples {
            session
                .inbox("a", 0.0)
                .message(&sample(i * 1_000_000, "rpm", proto::Data::Uint(1)));
        }
        // room for the popup, and for the hover text below the chip
        let height = match chip {
            Resting => 36.0,
            Hovered => 80.0,
            Open => 230.0,
        };
        let mut harness = builder(egui::vec2(width, height)).build_ui_state(
            move |ui, session: &mut Session| {
                paint_background(ui, ui.tokens().band);
                let layout = egui::Layout::right_to_left(egui::Align::Min);
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 32.0), layout, |ui| {
                    memory::gauge(ui, &session.store, &sizes);
                });
            },
            session,
        );
        harness.run_steps(2);
        match chip {
            Resting => {}
            Hovered => harness.get_by_label("Memory").hover(),
            Open => {
                harness.get_by_label("Memory").click();
                harness.event(egui::Event::PointerGone);
            }
        }
        harness.run_steps(4);
        shots.check(&mut harness, name);
    }

    // a recording larger than the limit, opened: the toast says from when it shows
    let mut recorded = Session::recording_from_start();
    for i in 0..200_000u64 {
        let sample = sample(i * 1_000_000, "rpm", proto::Data::Uint(1));
        recorded.inbox("a", 0.0).message(&sample);
    }
    let mut app = App::default();
    app.set_memory_limit(1 << 18);
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    app.open_all(file).expect("the recording opens");
    let mut harness = builder(egui::vec2(480.0, 140.0)).build_ui_state(
        |ui, app: &mut App| {
            paint_background(ui, ui.visuals().panel_fill);
            app.toasts.ui(ui.ctx(), ui.max_rect(), None);
        },
        app,
    );
    harness.run_steps(4);
    shots.check(&mut harness, "memory-toast");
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

fn state_shots(shots: &mut Shots) {
    // verifies REQ_APP_HL_CHOSEN, REQ_APP_HL_FOCUS, REQ_APP_HL_STATES
    // verifies REQ_APP_SF_CLICK_FILLS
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
        let mut harness = builder(egui::vec2(1080.0, 350.0)).build_ui_state(gallery_ui, gallery);
        shots.check_with(&mut harness, &format!("states-{name}"), render_gallery);
    }
}
