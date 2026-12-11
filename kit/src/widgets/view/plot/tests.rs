use super::*;
use crate::store::MemoryStore;
use crate::store::testing::{Asked, Recorded, append, block, receive};
use crate::widgets::testing::{
    ViewState, double_click, drag, harness_builder, hover_tooltip, view_harness,
};

/// A harness showing a plot of a trace `a` whose value is the time in seconds from 0
/// to 40 seconds, of which the last 20 seconds are shown.
fn plot_harness() -> egui_kittest::Harness<'static, ViewState<Plot>> {
    let mut model = MemoryStore::default();
    for second in 0..=40 {
        append(
            &mut model.traces,
            second * 1_000_000_000,
            "a",
            proto::Data::Float(second as f64),
        );
    }
    let mut plot = Plot::default();
    plot.traces.insert("a".to_owned());
    view_harness(plot, model, egui::vec2(400.0, 300.0), false)
}

#[test]
fn legend_slots_fit_the_kind_of_the_values() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    let mut model = MemoryStore::default();
    for (second, (int, bool)) in [(-3, true), (120, false)].into_iter().enumerate() {
        let timestamp = second as u64 * 1_000_000_000;
        for (path, value) in [("i", proto::Data::Int(int)), ("b", proto::Data::Bool(bool))] {
            append(&mut model.traces, timestamp, path, value);
        }
    }
    let numbers = |path| crate::widgets::view::numbers_of(&model, path).unwrap();
    let slot = |path| legend_slot(numbers(path), DisplayFormat::Default);
    // integers are written whole, as wide as the largest with its sign
    assert_eq!(slot("i"), (None, Some("-888".to_owned())));
    assert_eq!(slot("b"), (None, Some("false".to_owned())));
    let hex = legend_slot(numbers("i"), DisplayFormat::Hex);
    assert_eq!(hex, (None, None));
}

#[test]
fn values_in_the_title_legend_keep_their_place() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    use egui_kittest::kittest::Queryable;

    // the sign and the number of digits change, the decimals are fixed
    let values = [-0.14, 0.08026, 9.836, 1.5, -3.2];
    let texts = ["-0.140", "0.080", "9.836", "1.500", "-3.200"];
    let mut model = MemoryStore::default();
    for (second, value) in values.into_iter().enumerate() {
        append(
            &mut model.traces,
            second as u64 * 1_000_000_000,
            "v",
            proto::Data::Float(value),
        );
    }
    let mut plot = Plot::default();
    plot.traces.insert("v".to_owned());
    let mut harness = view_harness(plot, model, egui::vec2(400.0, 40.0), true);
    let mut right_edges = vec![];
    for (second, text) in texts.into_iter().enumerate() {
        let state = harness.state_mut();
        state.time.update(&state.model, 0.0);
        let latest = state.time.latest().unwrap();
        state
            .time
            .set_cursor(latest - (values.len() - 1 - second) as f64);
        harness.run();
        right_edges.push(harness.get_by_label(text).rect().max.x);
    }
    assert!(
        right_edges
            .windows(2)
            .all(|pair| (pair[0] - pair[1]).abs() < 0.01),
        "{right_edges:?}"
    );
}

/// The y range of `plot`, the panned or zoomed one or else the fitted one.
fn shown_y(state: &ViewState<Plot>) -> (f64, f64) {
    state.view.shown_y(&state.model).unwrap()
}

#[test]
fn the_y_axis_fits_all_values_and_not_only_the_shown_ones() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    let mut harness = plot_harness();
    harness.run();
    let (start, _) = harness.state().time.range().unwrap();
    assert!(start > 10.0, "{start}");
    let (low, high) = shown_y(harness.state());
    assert!(low < 0.0 && high > 40.0, "{low} {high}");
    assert!(harness.state().view.y_view.is_none());
}

#[test]
fn a_vertical_drag_pans_the_y_axis_and_a_double_click_fits_it_again() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_AXES, REQ_VIS_TOOLTIP
    let mut harness = plot_harness();
    harness.run();
    let range = harness.state().time.range();
    let (low, high) = shown_y(harness.state());

    // a horizontal drag pans the time and leaves the y axis
    drag(
        &mut harness,
        egui::pos2(150.0, 150.0),
        egui::pos2(250.0, 152.0),
    );
    assert_ne!(harness.state().time.range(), range);
    assert!(harness.state().view.y_view.is_none());

    // a vertical drag pans the y axis and leaves the time
    let range = harness.state().time.range();
    drag(
        &mut harness,
        egui::pos2(150.0, 100.0),
        egui::pos2(152.0, 200.0),
    );
    assert_eq!(harness.state().time.range(), range);
    let (panned_low, panned_high) = harness.state().view.y_view.unwrap();
    assert!(panned_low > low + 1.0, "{panned_low} {low}");
    assert!(((panned_high - panned_low) - (high - low)).abs() < 1.0e-6);
    // and stays so in later frames
    harness.run();
    assert_eq!(harness.state().view.y_view, Some((panned_low, panned_high)));

    // a double click fits it again; the time stays as it was
    let range = harness.state().time.range();
    assert!(!harness.state().time.cursor_is_set());
    double_click(&mut harness, egui::pos2(200.0, 150.0));
    assert!(harness.state().view.y_view.is_none());
    assert_eq!(harness.state().time.range(), range);
    assert!(!harness.state().time.cursor_is_set());
}

#[test]
fn the_wheel_with_alt_zooms_the_y_axis_only() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_WHEEL, REQ_VIS_TOOLTIP
    let mut harness = plot_harness();
    harness.run();
    let range = harness.state().time.range();
    let (low, high) = shown_y(harness.state());

    let at = egui::pos2(200.0, 150.0);
    harness.hover_at(at);
    harness.run();
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::ALT));
    harness.run();
    let ctx = harness.ctx.clone();
    let input = harness.input_mut();
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 100.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::ALT,
        source: egui::MouseWheelSource::Wheel,
    });
    super::super::zoom_with_wheel(&ctx, input);
    harness.run_steps(60);

    assert_eq!(harness.state().time.range(), range);
    let (zoomed_low, zoomed_high) = harness.state().view.y_view.unwrap();
    assert!(
        zoomed_high - zoomed_low < (high - low) * 0.9,
        "{zoomed_low} {zoomed_high}"
    );
}

#[test]
fn stats_of_shown_traces_are_shown_below_the_plot() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_STATS, REQ_VIS_TOOLTIP
    use egui_kittest::kittest::Queryable;
    use stats::Stat;

    let mut harness = plot_harness();
    let measurement = |trace: &str, stat| Measurement {
        trace: trace.to_owned(),
        stat,
    };
    harness.state_mut().view.stats = vec![
        measurement("a", Stat::Max),
        measurement("a", Stat::Frequency),
        measurement("b", Stat::Min),
    ];
    harness.run();
    // the last 20 of 40 seconds of a ramp are shown
    assert!(harness.query_by_label("Max(a)").is_some());
    assert!(harness.query_by_label("40").is_some());
    // a ramp has no cycles, and b is not shown
    assert!(harness.query_by_label("Freq(a)").is_some());
    assert!(harness.query_by_label("—").is_some());
    assert!(harness.query_by_label("Min(b)").is_none());
    assert_eq!(harness.state().view.stats.len(), 3, "stats of b are kept");
}

#[test]
fn stats_are_saved_with_the_plot() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_STATS, REQ_VIS_TOOLTIP
    let mut plot = Plot::default();
    assert!(!serde_json::to_string(&plot).unwrap().contains("stats"));
    plot.stats.push(Measurement {
        trace: "a".to_owned(),
        stat: stats::Stat::PkPk,
    });
    let json = serde_json::to_string(&plot).unwrap();
    let loaded: Plot = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.stats, plot.stats);
}

#[test]
fn line_styles_of_traces_no_longer_shown_are_forgotten() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_LINE_STYLE, REQ_VIS_TOOLTIP, REQ_VIS_XY_LINES
    let mut styles = LineStyles::default();
    styles.set("a", LineStyle::Dashed);
    styles.set("b", LineStyle::Dotted);
    styles.set("c", LineStyle::Solid);
    assert_eq!(styles.0.len(), 2);
    styles.retain_shown(&["a".to_owned()].into());
    assert_eq!(styles.of("a"), LineStyle::Dashed);
    assert_eq!(styles.of("b"), LineStyle::Solid);
    assert_eq!(styles.0.len(), 1);
}

#[test]
fn patterns_of_long_lines_on_screen_become_solid() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_LINE_STYLE, REQ_VIS_TOOLTIP, REQ_VIS_XY_LINES
    let transform = egui_plot::PlotTransform::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0)),
        egui_plot::PlotBounds::from_min_max([0.0, 0.0], [1.0, 1.0]),
        egui::Vec2b::FALSE,
    );
    let short = [[0.0, 0.0], [1.0, 1.0]];
    assert_eq!(screen_length(&short, &transform), 2f32.sqrt() * 100.0);
    let dashed = LineStyle::Dashed.plot_style(&short, &transform);
    assert!(matches!(dashed, Some(egui_plot::LineStyle::Dashed { .. })));
    // zigzagging from bottom to top, a gap does not count
    let mut long: Vec<[f64; 2]> = (0..1_000).map(|i| [0.0, f64::from(i % 2)]).collect();
    long.push([f64::NAN, 0.0]);
    assert!(screen_length(&long, &transform) > MAX_PATTERN_LENGTH);
    let dotted = LineStyle::Dotted.plot_style(&long, &transform);
    assert_eq!(dotted, Some(egui_plot::LineStyle::Solid));
    assert_eq!(LineStyle::None.plot_style(&short, &transform), None);
}

#[test]
fn a_bool_trace_steps_also_under_linear() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    let mut model = MemoryStore::default();
    for (path, value) in [
        ("f", proto::Data::Float(1.0)),
        ("b", proto::Data::Bool(true)),
    ] {
        append(&mut model.traces, 0, path, value);
    }
    let rows = [
        (Interpolation::Linear, "f", false),
        (Interpolation::Linear, "b", true),
        (Interpolation::Step, "f", true),
        (Interpolation::Step, "b", true),
    ];
    for (interpolation, path, stepped) in rows {
        let plot = Plot {
            interpolation,
            ..Plot::default()
        };
        assert_eq!(
            plot.steps(&model, path),
            stepped,
            "{interpolation:?} {path}"
        );
    }
}

#[test]
fn points_are_marked_as_auto_always_and_never_say() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    // on Auto, at least 8 points apart
    let rows = [
        (ShowPoints::Auto, 10, 80.0, true),
        (ShowPoints::Auto, 11, 80.0, false),
        (ShowPoints::Always, 1000, 80.0, true),
        (ShowPoints::Never, 2, 80.0, false),
    ];
    for (points, count, width, shown) in rows {
        assert_eq!(points.shown(count, width), shown, "{points:?} {count}");
    }
}

/// The number of paths painted in the colour of the first trace: its line segments.
fn curves(harness: &egui_kittest::Harness<'_, ViewState<Plot>>) -> usize {
    let color = theme::trace_color(&harness.ctx.global_style().visuals, 0);
    (harness.output().shapes.iter())
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Path(path)
                if path.stroke.color == egui::epaint::ColorMode::Solid(color))
        })
        .count()
}

#[test]
fn nulls_leave_a_gap_or_are_connected_over() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    for (connect_nulls, lines) in [(false, 2), (true, 1)] {
        let mut model = MemoryStore::default();
        for second in 0..=40 {
            let value = match second {
                30 => proto::Data::Null,
                _ => proto::Data::Float(1.0),
            };
            append(&mut model.traces, second * 1_000_000_000, "a", value);
        }
        let plot = Plot {
            traces: ["a".to_owned()].into(),
            connect_nulls,
            ..Plot::default()
        };
        let mut harness = view_harness(plot, model, egui::vec2(400.0, 300.0), false);
        harness.run();
        assert_eq!(curves(&harness), lines, "connect {connect_nulls}");
    }
}

#[test]
fn the_y_axis_shows_the_shared_unit_unless_labelled() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    for (y_label, shown) in [("", "V"), ("Volts", "Volts")] {
        let (_, model) = tooltip_model();
        let plot = Plot {
            traces: ["a".to_owned()].into(),
            y_label: y_label.to_owned(),
            ..Plot::default()
        };
        let mut harness = view_harness(plot, model, egui::vec2(400.0, 300.0), false);
        harness.run();
        // the label of the y axis is the text turned upright
        let labels: Vec<&str> = (harness.output().shapes.iter())
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.angle != 0.0 => Some(text.galley.text()),
                _ => None,
            })
            .collect();
        assert_eq!(labels, [shown], "{y_label:?}");
    }
}

#[test]
fn the_legend_goes_to_the_title_row_a_corner_or_nowhere() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    use egui_kittest::kittest::Queryable;
    use egui_plot::Corner;
    // the corner in a view with a title row and in one without
    let rows = [
        (LegendPlacement::Title, None, Some(Corner::RightTop)),
        (
            LegendPlacement::TopLeft,
            Some(Corner::LeftTop),
            Some(Corner::LeftTop),
        ),
        (
            LegendPlacement::TopRight,
            Some(Corner::RightTop),
            Some(Corner::RightTop),
        ),
        (
            LegendPlacement::BottomLeft,
            Some(Corner::LeftBottom),
            Some(Corner::LeftBottom),
        ),
        (
            LegendPlacement::BottomRight,
            Some(Corner::RightBottom),
            Some(Corner::RightBottom),
        ),
        (LegendPlacement::Hidden, None, None),
    ];
    for (legend, titled, untitled) in rows {
        assert_eq!(legend.corner(true), titled, "{legend:?}");
        assert_eq!(legend.corner(false), untitled, "{legend:?}");
        let (_, model) = declared_model();
        let plot = Plot {
            traces: ["a".to_owned()].into(),
            legend,
            ..Plot::default()
        };
        let harness = view_harness(plot, model, egui::vec2(400.0, 40.0), true);
        let in_title = harness.query_by_label("a").is_some();
        assert_eq!(in_title, legend == LegendPlacement::Title, "{legend:?}");
    }
}

#[test]
fn steps_hold_each_value() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_PROPS, REQ_VIS_TOOLTIP
    let stepped = steps(&[[0.0, 1.0], [1.0, 0.0], [3.0, 1.0]]);
    assert_eq!(
        stepped,
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [3.0, 0.0], [3.0, 1.0]]
    );
}

/// `a` is 1.5 V every second, `b` 2 until 20 s and null from 21 s, `c` never received.
fn tooltip_model() -> (Plot, MemoryStore) {
    let mut model = MemoryStore::default();
    for second in 0..=40u64 {
        let timestamp = second * 1_000_000_000;
        append(&mut model.traces, timestamp, "a", proto::Data::Float(1.5));
        let value = if second <= 20 {
            proto::Data::Float(2.0)
        } else {
            proto::Data::Null
        };
        append(&mut model.traces, timestamp, "b", value);
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "a".into(),
        unit: "V".into(),
        ..Default::default()
    });
    let mut plot = Plot::default();
    plot.traces.extend(["a", "b", "c"].map(str::to_owned));
    (plot, model)
}

#[test]
fn the_tooltip_has_the_time_and_a_row_per_trace() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    use super::super::tooltip::{Header, Label, Row, TraceName, Value};
    let (plot, model) = tooltip_model();
    let tooltip = plot.tooltip(
        &model,
        &super::super::NO_FORMATS,
        30_000_000_000,
        (TimeBase::SinceBoot, 3),
        None,
    );
    let label = |name: &str, index| {
        Label::Trace(TraceName {
            name: name.into(),
            path: name.into(),
            index,
        })
    };
    assert_eq!(tooltip.header, Some(Header::Text("0:00:30.000".into())));
    assert_eq!(
        tooltip.groups,
        [vec![
            Row::new(label("a", 0), [Value::text("1.5 V")]),
            Row::new(label("b", 1), [Value::faint("null")]),
            Row::new(label("c", 2), [Value::missing()]),
        ]]
    );
}

#[test]
fn the_tooltip_of_a_curve_of_steps_has_the_value_held_at_the_time() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    use super::super::tooltip::Value;
    let mut model = MemoryStore::default();
    for (seconds, value) in [(10, 1.0), (20, 2.0)] {
        append(
            &mut model.traces,
            seconds * 1_000_000_000,
            "a",
            proto::Data::Float(value),
        );
    }
    let mut plot = Plot::default();
    plot.traces.insert("a".to_owned());
    // nearer the second sample, while the first is held
    let value = |plot: &Plot, t| {
        let tooltip = plot.tooltip(
            &model,
            &super::super::NO_FORMATS,
            t,
            (TimeBase::SinceBoot, 3),
            None,
        );
        tooltip.groups[0][0].values.clone()
    };
    assert_eq!(value(&plot, 19_000_000_000), [Value::text("2")]);
    plot.interpolation = Interpolation::Step;
    assert_eq!(value(&plot, 19_000_000_000), [Value::text("1")]);
    assert_eq!(value(&plot, 20_000_000_000), [Value::text("2")]);
    // no value is held before the first sample
    assert_eq!(value(&plot, 9_000_000_000), [Value::missing()]);
}

#[test]
fn the_curve_nearest_the_pointer_within_12_points_is_the_one_under_it() {
    // verifies REQ_META_TOOLTIP, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    let values = [0.0, 10.0, 5.0];
    assert_eq!(nearest_curve(&values, 9.0, 2.0), Some(1));
    assert_eq!(nearest_curve(&values, 9.0, 10.0), Some(1));
    assert_eq!(nearest_curve(&values, 9.0, 20.0), None);
    assert_eq!(nearest_curve(&[f64::NAN, 3.0], 3.1, 10.0), Some(1));
}

#[test]
fn the_tooltip_describes_the_trace_near_the_pointer() {
    // verifies REQ_META_TOOLTIP, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    use super::super::tooltip::Footer;
    let (plot, mut model) = tooltip_model();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "a".into(),
        description: "Supply voltage".into(),
        ..Default::default()
    });
    let tooltip = |near| {
        plot.tooltip(
            &model,
            &super::super::NO_FORMATS,
            30_000_000_000,
            (TimeBase::SinceBoot, 3),
            near,
        )
    };
    assert_eq!(
        tooltip(Some("a")).footer,
        Some(Footer {
            name: "a".into(),
            description: "Supply voltage".into()
        })
    );
    assert_eq!(tooltip(None).footer, None);
    assert_eq!(tooltip(Some("b")).footer, None);
}

#[test]
fn hovering_the_plot_shows_the_tooltip() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    let (plot, model) = tooltip_model();
    let mut harness = view_harness(plot, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    hover_tooltip(&mut harness, egui::pos2(200.0, 150.0));
    let texts = super::super::tooltip::shown_texts(&harness);
    let find = |text: &str| {
        texts
            .iter()
            .find(|(shown, _)| shown == text)
            .unwrap_or_else(|| panic!("{text} in {texts:?}"))
            .1
    };
    for name in ["a", "b", "c"] {
        find(name);
    }
    assert!(texts[0].0.starts_with("0:00:"), "{texts:?}");
    let right = find("1.5 V").right();
    assert_eq!(find("null").right(), right);
    assert_eq!(find("—").right(), right);
}

#[test]
fn a_plot_shows_blocks_as_single_samples() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_TOOLTIP
    let values = [1.0, 2.0, 3.0].map(proto::Data::Float).to_vec();
    let times = proto::SampleTimes::Period {
        timestamp: 1000,
        period: 10,
    };
    let adc = block("adc", values, times);
    let (mut blocks, mut singles) = (MemoryStore::default(), MemoryStore::default());
    receive(&mut blocks, "a", &proto::Message::Samples(adc.clone()));
    for sample in adc.to_samples() {
        receive(&mut singles, "a", &proto::Message::Sample(sample));
    }
    let mut plot = Plot::default();
    plot.traces.insert("adc".to_owned());
    for t in [1010, 1020] {
        let tooltip = |model| {
            plot.tooltip(
                model,
                &super::super::NO_FORMATS,
                t,
                (TimeBase::SinceBoot, 3),
                None,
            )
        };
        assert_eq!(tooltip(&blocks), tooltip(&singles));
    }
}

#[test]
fn labels_show_in_the_title_legend() {
    // verifies REQ_META_LABELS, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER
    // verifies REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    use egui_kittest::kittest::Queryable;

    let mut model = MemoryStore::default();
    for (second, value) in [0, 1, 3].into_iter().enumerate() {
        append(
            &mut model.traces,
            second as u64 * 1_000_000_000,
            "m",
            proto::Data::Uint(value),
        );
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "m".into(),
        unit: "x".into(),
        labels: [(0, "Idle".to_owned()), (1, "warn".to_owned())].into(),
        ..Default::default()
    });
    let numbers = crate::widgets::view::numbers_of(&model, "m").unwrap();
    assert_eq!(legend_slot(numbers, DisplayFormat::Labels), (None, None));
    let mut plot = Plot::default();
    plot.traces.insert("m".to_owned());
    let mut harness = view_harness(plot, model, egui::vec2(400.0, 40.0), true);
    let state = harness.state_mut();
    state.time.update(&state.model, 0.0);
    let latest = state.time.latest().unwrap();
    state.time.set_cursor(latest - 1.0);
    harness.run();
    harness.get_by_label("warn");
}

/// A model of traces `a` (declares 0 to 100, samples 10 and 120) and `b` (no range,
/// samples -5 and 5), and a plot showing `paths`.
fn fit_model(paths: &[&str]) -> (Plot, MemoryStore) {
    let mut model = MemoryStore::default();
    for (path, values) in [("a", [10.0, 120.0]), ("b", [-5.0, 5.0])] {
        for (timestamp, value) in values.into_iter().enumerate() {
            append(
                &mut model.traces,
                timestamp as u64 * 1_000_000,
                path,
                proto::Data::Float(value),
            );
        }
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "a".into(),
        range: Some(proto::ExpectedRange {
            min: 0.0,
            max: 100.0,
        }),
        ..Default::default()
    });
    let plot = Plot {
        traces: paths.iter().map(|&path| path.to_owned()).collect(),
        ..Plot::default()
    };
    (plot, model)
}

#[test]
fn expected_fits_the_declared_ranges_grown_by_the_values() {
    // verifies REQ_META_FIT_PLOT, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    let (mut plot, model) = fit_model(&["a", "b"]);
    assert_eq!(plot.range_y(&model), Some((-5.5, 120.0)));
    plot.fit = Fit::Values;
    assert_eq!(plot.range_y(&model), Some((-11.25, 126.25)));

    let (mut plot, model) = fit_model(&["a"]);
    assert_eq!(plot.range_y(&model), Some((0.0, 120.0)));
    plot.fit = Fit::Values;
    assert_eq!(plot.range_y(&model), Some((4.5, 125.5)));

    let (mut plot, model) = fit_model(&["b"]);
    assert_eq!(plot.range_y(&model), Some((-5.5, 5.5)));
    plot.fit = Fit::Values;
    assert_eq!(plot.range_y(&model), Some((-5.5, 5.5)));
}

#[test]
fn a_typed_end_overrides_the_fit_and_clearing_it_returns() {
    // verifies REQ_META_FIT_PLOT, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_RANGE, REQ_VIS_TOOLTIP
    let (mut plot, model) = fit_model(&["a", "b"]);
    plot.y_min = Some(-1.0);
    assert_eq!(plot.shown_y(&model), Some((-1.0, 120.0)));
    plot.y_min = None;
    assert_eq!(plot.shown_y(&model), Some((-5.5, 120.0)));
}

#[test]
fn the_hint_of_an_end_is_the_end_in_use() {
    // verifies REQ_META_FIT_PLOT, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    assert_eq!(super::super::end_hint(Some(-5.5)), "-5.5");
    assert_eq!(super::super::end_hint(Some(120.0)), "120");
    assert_eq!(super::super::end_hint(None), "auto");
}

/// Whether the Y axis properties of `plot` of `model` offer "Fit to".
fn offers_fit((plot, model): (Plot, MemoryStore)) -> bool {
    use egui_kittest::kittest::Queryable;
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (plot, model): &mut (Plot, MemoryStore)| {
            let connected = Default::default();
            let context = PropertiesContext {
                store: model,
                connected: &connected,
                plots: &super::super::NO_PLOTS,
            };
            plot.properties_ui(ui, &context);
        },
        (plot, model),
    );
    harness.run();
    harness.query_by_label("Fit to").is_some()
}

#[test]
fn fit_to_is_offered_only_while_a_shown_trace_declares_a_range() {
    // verifies REQ_META_FIT_PLOT, REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER
    // verifies REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    assert!(offers_fit(fit_model(&["a", "b"])));
    assert!(!offers_fit(fit_model(&["b"])));
}

/// A plot of `a`, declared with the range 0 to 100, and `b`, declared with a
/// description, neither with samples.
fn declared_model() -> (Plot, MemoryStore) {
    let mut model = MemoryStore::default();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "a".into(),
        range: Some(proto::ExpectedRange {
            min: 0.0,
            max: 100.0,
        }),
        ..Default::default()
    });
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "b".into(),
        description: "Pressure".into(),
        ..Default::default()
    });
    let plot = Plot {
        traces: ["a".to_owned(), "b".to_owned()].into(),
        ..Plot::default()
    };
    (plot, model)
}

#[test]
fn a_plot_of_declared_traces_is_empty_with_its_legend_and_range() {
    // verifies REQ_META_DECLARED_PLOT, REQ_PROTO_SAMPLES_APPLY, REQ_SEL_DECLARED_PICK
    // verifies REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT, REQ_VIS_TOOLTIP
    use egui_kittest::kittest::{NodeT, Queryable};
    let (plot, model) = declared_model();
    assert_eq!(plot.shown_y(&model), Some((0.0, 100.0)));
    assert!(offers_fit(declared_model()));
    // the legend names the traces, with no value
    let harness = view_harness(plot, model, egui::vec2(400.0, 40.0), true);
    let labels: Vec<String> = (harness.query_all_by_role(egui::accesskit::Role::Label))
        .filter_map(|label| label.accesskit_node().value())
        .collect();
    assert_eq!(labels, ["a", "b"]);

    // no curve and no hint until samples arrive
    let (plot, model) = declared_model();
    let mut harness = view_harness(plot, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    assert_eq!(curves(&harness), 0);
    assert!(
        harness
            .query_by_label_contains(super::super::CHECK_TRACES)
            .is_none()
    );
    for second in 0..=10 {
        let timestamp = second * 1_000_000_000;
        append(
            &mut harness.state_mut().model.traces,
            timestamp,
            "a",
            proto::Data::Float(50.0),
        );
    }
    harness.run();
    assert!(curves(&harness) > 0);
}

#[test]
fn the_curve_is_drawn_from_buckets_of_time_and_sparse_ones_as_they_are() {
    // verifies REQ_PROTO_SAMPLES_APPLY, REQ_VIS_DIST_BOX_HOVER, REQ_VIS_HIST_HOVER, REQ_VIS_PLOT
    // verifies REQ_VIS_PLOT_M4, REQ_VIS_PLOT_SPARSE, REQ_VIS_TOOLTIP
    const S: u64 = 1_000_000_000;
    let (a, b) = (S, 2 * S);
    // dense: a million samples in the range, sparse: about 3 in each of its 800 buckets
    for (step, sparse) in [(1_000, false), (400_000, true)] {
        let samples: Vec<(u64, Option<f64>)> = (0..=2 * S / step)
            .map(|k| {
                let time = S / 2 + k * step;
                let value = match time {
                    1_250_000_000 => Some(1000.0),
                    1_500_000_000..1_510_000_000 => None,
                    _ => Some((k % 10) as f64),
                };
                (time, value)
            })
            .collect();
        let mut store = Recorded::default();
        for &(time, value) in &samples {
            let data = value.map_or(proto::Data::Null, proto::Data::Float);
            append(&mut store.memory.traces, time, "a", data);
        }
        let points = curve(&store, "a", (a, b), 0, 400).unwrap();

        let asked = store.asked.borrow();
        let buckets = asked
            .iter()
            .find_map(|asked| match asked {
                Asked::Buckets((a, b), every, aggs) => Some(((*a, *b), *every, &aggs[..4])),
                _ => None,
            })
            .unwrap();
        let m4 = [Agg::First, Agg::Min, Agg::Max, Agg::Last];
        assert_eq!(buckets, ((a, b), Every::Count(800), &m4[..]), "{step}");
        assert!(
            asked.contains(&Asked::At(a - 1, Pick::AtOrBefore)),
            "{step}"
        );
        assert!(asked.contains(&Asked::At(b + 1, Pick::AtOrAfter)), "{step}");
        assert_eq!(asked.contains(&Asked::Raw((a, b), 3200)), sparse, "{step}");

        let x = |time: u64| time as f64 / S as f64;
        assert!(points.windows(2).all(|pair| pair[0][0] <= pair[1][0]));
        // the spike at its time, the edges beyond the range
        assert!(points.contains(&[1.25, 1000.0]), "{step}");
        assert_eq!(points[0], [x(a - step), 9.0], "{step}");
        assert_eq!(points[points.len() - 1], [x(b + step), 1.0], "{step}");
        // the nulls leave a gap: no line across them
        let (gap_start, gap_end) = (1.5, 1.51);
        assert!(points.windows(2).all(|pair| {
            pair.iter().any(|point| point[1].is_nan())
                || pair[1][0] < gap_start
                || pair[0][0] >= gap_end
        }));
        if sparse {
            // the points of the old drawing: the samples in the range and one beyond
            let old: Vec<[u64; 2]> = (samples.iter())
                .filter(|(time, _)| (a - step..=b + step).contains(time))
                .map(|&(time, value)| [x(time), value.unwrap_or(f64::NAN)].map(f64::to_bits))
                .collect();
            let drawn: Vec<[u64; 2]> = points.iter().map(|point| point.map(f64::to_bits)).collect();
            assert_eq!(drawn, old);
        }
    }
}
