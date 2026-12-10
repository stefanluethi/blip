use super::*;
use crate::store::MemoryStore;
use crate::store::Window;
use crate::store::testing::append;
use proto::Data;

/// A model with the given samples, one every second.
fn model(samples: &[(&str, Data)]) -> MemoryStore {
    let mut model = MemoryStore::default();
    for (second, (path, value)) in samples.iter().enumerate() {
        append(
            &mut model.traces,
            second as u64 * 1_000_000_000,
            path,
            value.clone(),
        );
    }
    model
}

fn spans(runs: &[Run]) -> Vec<(f64, f64, Option<usize>)> {
    runs.iter()
        .map(|run| (run.start, run.end, run.index))
        .collect()
}

#[test]
fn equal_values_form_one_run_and_nulls_leave_gaps() {
    let model = model(&[
        ("s", Data::from("idle")),
        ("s", Data::from("idle")),
        ("s", Data::from("run")),
        ("s", Data::Null),
        ("s", Data::from("run")),
    ]);
    let samples = StateSamples::of(&model, "s", DisplayFormat::Default, Window::ALL).unwrap();
    let runs = runs(samples, (0.0, 10.0), 6.0, 0.0, 0);
    assert_eq!(
        spans(&runs),
        [
            (0.0, 2.0, Some(0)),
            (2.0, 3.0, Some(2)),
            (4.0, 6.0, Some(4))
        ]
    );
    assert_eq!(samples.label(2), "run");
}

#[test]
fn runs_start_before_the_range() {
    let model = model(&[
        ("b", Data::Bool(true)),
        ("b", Data::Bool(true)),
        ("b", Data::Bool(false)),
        ("b", Data::Bool(false)),
    ]);
    let samples = StateSamples::of(&model, "b", DisplayFormat::Default, Window::ALL).unwrap();
    assert!(samples.is_bool());
    let runs = runs(samples, (1.5, 2.5), 3.0, 0.0, 0);
    // the run starts at the sample before the range, which is enough to draw it
    assert_eq!(spans(&runs), [(1.0, 2.0, Some(1)), (2.0, 3.0, Some(2))]);
}

#[test]
fn neighbouring_narrow_runs_are_merged() {
    let run = |start, end, index| Run { start, end, index };
    let merged = merge_narrow(
        vec![
            run(0.0, 5.0, Some(0)),
            run(5.0, 5.1, Some(1)),
            run(5.1, 5.2, Some(2)),
            run(5.2, 9.0, Some(3)),
            run(9.0, 9.1, Some(4)),
        ],
        1.0,
    );
    assert_eq!(
        spans(&merged),
        [
            (0.0, 5.0, Some(0)),
            (5.0, 5.2, None),
            (5.2, 9.0, Some(3)),
            (9.0, 9.1, Some(4))
        ]
    );
}

#[test]
fn integer_states_get_distinct_colors() {
    let colors: BTreeSet<[u8; 4]> = (0..4)
        .map(|state| {
            let color = state_color(&state.to_string(), false, &egui::Visuals::light());
            color.unwrap().to_array()
        })
        .collect();
    assert_eq!(colors.len(), 4);
    assert_eq!(
        state_color("idle", false, &egui::Visuals::dark()),
        state_color("idle", false, &egui::Visuals::dark())
    );
}

#[test]
fn false_bools_are_empty_and_log_levels_take_their_colors() {
    let visuals = egui::Visuals::dark();
    assert_eq!(state_color("false", true, &visuals), None);
    assert!(state_color("true", true, &visuals).is_some());
    let debug = theme::level_color(&visuals, LogLevel::Debug);
    assert_eq!(state_color("DEBUG", false, &visuals), Some(debug));
    assert_eq!(state_color("debug", false, &visuals), Some(debug));
}

/// `state` is "idle" at 0 s and null at 2 s, `on` true at 1 s, `speed` 1200 rpm at 3 s,
/// `temp` never received.
fn tooltip_view_model() -> (States, MemoryStore) {
    let mut model = MemoryStore::default();
    let mut append = |second: u64, path: &str, value: Data| {
        append(&mut model.traces, second * 1_000_000_000, path, value);
    };
    append(0, "motor.state", Data::from("idle"));
    append(1, "motor.on", Data::Bool(true));
    append(2, "motor.state", Data::Null);
    append(3, "motor.speed", Data::Int(1200));
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "motor.speed".into(),
        unit: "rpm".into(),
        ..Default::default()
    });
    let mut states = States::default();
    states
        .traces
        .extend(["motor.on", "motor.speed", "motor.state", "motor.temp"].map(str::to_owned));
    (states, model)
}

#[test]
fn the_row_under_the_pointer_is_found_by_its_height() {
    assert_eq!(row_at(2.2, 3), Some(0));
    assert_eq!(row_at(0.0, 3), Some(2));
    assert_eq!(row_at(-0.6, 3), None);
    assert_eq!(row_at(2.6, 3), None);
}

#[test]
fn the_tooltip_describes_the_row_and_writes_labels_with_the_number() {
    use super::super::tooltip::{Footer, Label, Row, Value};
    let (states, mut model) = tooltip_view_model();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "motor.speed".into(),
        unit: "rpm".into(),
        description: "Shaft speed".into(),
        labels: [(1200, "Fast".to_owned())].into(),
        ..Default::default()
    });
    let tooltip = states.tooltip(
        &model,
        &super::super::NO_FORMATS,
        3_500_000_000,
        (TimeBase::SinceBoot, 3),
        Some(1),
    );
    assert_eq!(
        tooltip.footer,
        Some(Footer {
            name: "speed".into(),
            description: "Shaft speed".into()
        })
    );
    assert_eq!(
        tooltip.groups[0][1],
        Row::new(
            Label::Weak("speed".into()),
            [Value::text("Fast"), Value::faint("1200 rpm")]
        )
    );
    let none = states.tooltip(
        &model,
        &super::super::NO_FORMATS,
        3_500_000_000,
        (TimeBase::SinceBoot, 3),
        None,
    );
    assert_eq!(none.footer, None);
}

#[test]
fn the_tooltip_has_the_time_and_the_state_of_each_trace() {
    use super::super::tooltip::{Header, Label, Row, Value};
    let (states, model) = tooltip_view_model();
    let tooltip = |t| {
        states.tooltip(
            &model,
            &super::super::NO_FORMATS,
            t,
            (TimeBase::SinceBoot, 3),
            None,
        )
    };
    let rows = |speed: Value| {
        let row = |name: &str, value| Row::new(Label::Weak(name.into()), [value]);
        vec![
            row("on", Value::text("true")),
            row("speed", speed),
            row("state", Value::faint("null")),
            row("temp", Value::missing()),
        ]
    };
    let early = tooltip(2_500_000_000);
    assert_eq!(early.header, Some(Header::Text("0:00:02.500".into())));
    assert_eq!(early.groups, [rows(Value::missing())]);
    let late = tooltip(3_500_000_000);
    assert_eq!(late.groups, [rows(Value::text("1200 rpm"))]);
}

#[test]
fn hovering_the_states_shows_the_tooltip() {
    let (states, model) = tooltip_view_model();
    let mut harness =
        super::super::tests::view_harness(states, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    harness.hover_at(egui::pos2(200.0, 150.0));
    harness.run_steps(40);
    let texts = super::super::tooltip::shown_texts(&harness);
    for name in ["on", "speed", "state", "temp"] {
        assert!(
            texts.iter().any(|(shown, _)| shown == name),
            "{name} in {texts:?}"
        );
    }
    assert!(texts[0].0.starts_with("0:00:"), "{texts:?}");
}

#[test]
fn bands_write_labels_and_keep_the_colour_of_the_number() {
    let mut model = model(&[
        ("m", Data::Uint(0)),
        ("m", Data::Uint(1)),
        ("m", Data::Uint(3)),
    ]);
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "m".into(),
        labels: [(0, "Idle".to_owned()), (1, "warn".to_owned())].into(),
        ..Default::default()
    });
    let samples = StateSamples::of(&model, "m", DisplayFormat::Labels, Window::ALL).unwrap();
    let texts: Vec<_> = (0..3).map(|index| samples.text(index)).collect();
    assert_eq!(texts, ["Idle", "warn", "3"]);
    // a label that is a log level name takes the level colour
    let keys: Vec<_> = (0..3).map(|index| samples.label(index)).collect();
    assert_eq!(keys, ["0", "warn", "3"]);
    let samples = StateSamples::of(&model, "m", DisplayFormat::Default, Window::ALL).unwrap();
    let texts: Vec<_> = (0..3).map(|index| samples.text(index)).collect();
    assert_eq!(texts, ["0", "1", "3"]);
}

#[test]
fn long_names_are_cut_off_to_the_width_of_the_axis() {
    // each character 10 points wide, "…" too
    let width_of = |text: &str| 10.0 * text.chars().count() as f32;
    assert_eq!(cut_off("state", 50.0, width_of), "state");
    assert_eq!(cut_off("log_level", 50.0, width_of), "log_…");
    assert_eq!(cut_off("µs_long", 30.0, width_of), "µs…");
    assert_eq!(cut_off("abc", 5.0, width_of), "…");
}

/// A harness of `size` showing the states of "s", idle from 0 s and busy from 19.5 s
/// to 20 s, with the bands `band_height` high and labelled if `show_values`.
fn banded(
    band_height: f64,
    show_values: bool,
    size: egui::Vec2,
) -> egui_kittest::Harness<'static, super::super::tests::ViewState<States>> {
    let mut model = MemoryStore::default();
    for (seconds, value) in [(0.0, "idle"), (19.5, "busy"), (20.0, "busy")] {
        let timestamp = (seconds * 1e9) as u64;
        append(&mut model.traces, timestamp, "s", Data::from(value));
    }
    let states = States {
        traces: ["s".to_owned()].into(),
        band_height,
        show_values,
    };
    let mut harness = super::super::tests::view_harness(states, model, size, false);
    harness.run();
    harness
}

/// The height of the band of "idle" in `harness` and the values written on bands.
fn painted<State>(harness: &egui_kittest::Harness<'_, State>) -> (f32, Vec<String>) {
    let visuals = harness.ctx.global_style().visuals.clone();
    let idle = state_color("idle", false, &visuals).expect("a colour");
    let fill = theme::tint(&visuals, idle);
    let shapes = &harness.output().shapes;
    let height = (shapes.iter())
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Path(path) if path.fill == fill => {
                Some(clipped.shape.visual_bounding_rect().height())
            }
            _ => None,
        })
        .expect("the band of idle");
    let values = (shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if ["idle", "busy"].contains(&text.galley.text()) => {
                Some(text.galley.text().to_owned())
            }
            _ => None,
        })
        .collect();
    (height, values)
}

#[test]
fn the_band_height_is_a_fraction_of_the_row_from_a_fifth_to_all() {
    let size = egui::vec2(400.0, 300.0);
    let (row, _) = painted(&banded(1.0, true, size));
    for band_height in [0.2, 0.5, 0.8] {
        let (height, _) = painted(&banded(band_height, true, size));
        let expected = band_height as f32 * row;
        assert!(
            (height - expected).abs() < 1.0,
            "{band_height}: {height} of {row}"
        );
    }
    // the property keeps the height from 0.2 to 1
    for (set, kept) in [(0.1, 0.2), (0.5, 0.5), (1.5, 1.0)] {
        let mut view = super::super::View::new(super::super::ViewType::States, "S".to_owned());
        if let super::super::ViewKind::States(states) = &mut view.kind {
            states.band_height = set;
        }
        let harness = super::super::tests::properties_harness(
            MemoryStore::default(),
            view,
            super::super::Plots::default(),
        );
        let super::super::ViewKind::States(states) = &harness.state().kind else {
            panic!("a states view");
        };
        assert_eq!(states.band_height, kept, "{set}");
    }
}

#[test]
fn values_label_only_the_bands_wide_and_high_enough() {
    let (tall, low) = (egui::vec2(400.0, 300.0), egui::vec2(400.0, 80.0));
    // busy is too narrow for its text, and a fifth of the low row too low
    for (band_height, show_values, size, values) in [
        (1.0, true, tall, vec!["idle"]),
        (1.0, false, tall, vec![]),
        (1.0, true, low, vec!["idle"]),
        (0.2, true, low, vec![]),
    ] {
        let (height, painted) = painted(&banded(band_height, show_values, size));
        assert_eq!(
            painted, values,
            "{band_height} {show_values} {size:?}: {height}"
        );
    }
}
