use super::*;
use crate::store::MemoryStore;
use crate::store::testing::append;
use crate::widgets::testing::{ViewState, hover_tooltip, view_harness};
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

#[test]
fn runs_start_before_the_range() {
    // verifies REQ_LIB_QUERY_RUNS, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
    let model = model(&[
        ("b", Data::Bool(true)),
        ("b", Data::Bool(true)),
        ("b", Data::Bool(false)),
        ("b", Data::Bool(false)),
        ("other", Data::Float(0.0)),
    ]);
    let bool = |value| Some(Datum::Number(Number::Bool(value)));
    let second = 1_000_000_000;
    // the run starts at the sample before the range, which is enough to draw it
    let run = |start, end, value| Run { start, end, value };
    let shown = [
        run(second, Some(2 * second), bool(true)),
        run(2 * second, None, bool(false)),
    ];
    // a second and a half is narrow: the newest sample, after the range, holds until
    // the newest data at 4 s, so its run is wide and the narrow one before keeps its
    // value
    for min_width in [0, second * 3 / 2] {
        let range = (second * 3 / 2, second * 5 / 2);
        assert_eq!(runs(&model, "b", range, min_width), shown, "{min_width}");
    }
}

#[test]
fn integer_states_get_distinct_colors() {
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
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
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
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
    // verifies REQ_META_TOOLTIP, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
    assert_eq!(row_at(2.2, 3), Some(0));
    assert_eq!(row_at(0.0, 3), Some(2));
    assert_eq!(row_at(-0.6, 3), None);
    assert_eq!(row_at(2.6, 3), None);
}

#[test]
fn the_tooltip_describes_the_row_and_writes_labels_with_the_number() {
    // verifies REQ_META_LABELS, REQ_META_TOOLTIP, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER
    // verifies REQ_VIS_TOOLTIP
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
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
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
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
    let (states, model) = tooltip_view_model();
    let mut harness = view_harness(states, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    hover_tooltip(&mut harness, egui::pos2(200.0, 150.0));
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
    // verifies REQ_META_LABELS, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_TOOLTIP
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
    let values = [0, 1, 3].map(|value| Datum::Number(Number::Uint(value)));
    let written = |format| Written {
        format,
        labels: model.labels("m"),
    };
    let texts = values
        .each_ref()
        .map(|value| written(DisplayFormat::Labels).text(value));
    assert_eq!(texts, ["Idle", "warn", "3"]);
    // a label that is a log level name takes the level colour
    let keys = values
        .each_ref()
        .map(|value| written(DisplayFormat::Labels).label(value));
    assert_eq!(keys, ["0", "warn", "3"]);
    let texts = values
        .each_ref()
        .map(|value| written(DisplayFormat::Default).text(value));
    assert_eq!(texts, ["0", "1", "3"]);
}

#[test]
fn long_names_are_cut_off_to_the_width_of_the_axis() {
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HEATMAP, REQ_VIS_HIST_HOVER, REQ_VIS_STATES
    // verifies REQ_VIS_TABLE, REQ_VIS_TOOLTIP, REQ_VIS_XY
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
) -> egui_kittest::Harness<'static, ViewState<States>> {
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
    let mut harness = view_harness(states, model, size, false);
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
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_STATES_PROPS, REQ_VIS_TOOLTIP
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
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_STATES_PROPS, REQ_VIS_TOOLTIP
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
