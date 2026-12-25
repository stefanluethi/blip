use super::*;
use crate::store::MemoryStore;
use crate::store::testing::append;
use crate::widgets::testing::{ViewState, hover_tooltip, view_harness};
use proto::Data;

fn xy_of(paths: &[&str]) -> Xy {
    let mut xy = Xy {
        traces: paths.iter().map(|&path| path.to_owned()).collect(),
        ..Xy::default()
    };
    xy.assign_axes(&MemoryStore::default());
    xy
}

/// The lines of `xy` as owned pairs of x and y paths.
fn lines_of(xy: &Xy) -> Vec<(String, String)> {
    (xy.lines().into_iter())
        .map(|(x, y)| (x.to_owned(), y.to_owned()))
        .collect()
}

fn line(x: &str, y: &str) -> (String, String) {
    (x.to_owned(), y.to_owned())
}

#[test]
fn a_join_pairs_y_with_x_current_then_and_keeps_every_nth_with_the_newest() {
    // verifies REQ_LIB_QUERY_JOIN, REQ_VIS_XY_THIN
    let mut store = MemoryStore::default();
    let samples = [
        (1, "y", Data::Float(10.0)),
        (2, "x", Data::Float(1.0)),
        (2, "y", Data::Float(20.0)),
        (3, "y", Data::Float(30.0)),
        (4, "x", Data::Float(2.0)),
        (5, "y", Data::Null),
        (5, "s", Data::from("on")),
    ];
    for (time, path, data) in samples {
        append(&mut store.traces, time, path, data);
    }
    for time in 10..20 {
        append(
            &mut store.traces,
            time,
            "v",
            Data::Float((time - 10) as f64),
        );
    }
    // x denser than y and in parts of its own, starting after y and ending before it
    for time in 0..=3000 {
        if (100..=2000).contains(&time) {
            append(&mut store.traces, time, "d", Data::Float(time as f64));
        }
        if time % 3 == 0 {
            append(&mut store.traces, time, "e", Data::Float(time as f64));
        }
    }
    let joined = |x, y, range, max_points| {
        // NaN as `None`, to compare
        join(&store, (x, y), range, max_points).map(|points| {
            let value = |v: f64| (!v.is_nan()).then_some(v);
            (points.iter())
                .map(|&[x, y]| [value(x), value(y)])
                .collect::<Vec<_>>()
        })
    };
    let (none, some) = (None, Some);
    let paired = [
        [none, some(10.0)],
        [some(1.0), some(20.0)],
        [some(1.0), some(30.0)],
        [some(2.0), none],
    ];
    assert_eq!(joined("x", "y", (0, 9), 100), Some(paired.to_vec()));
    assert_eq!(joined("x", "y", (3, 3), 100), Some(vec![paired[2]]));
    // x with no sample in the range but one before it
    let points = (0..10).map(|v| [some(2.0), some(v as f64)]).collect();
    assert_eq!(joined("x", "v", (10, 19), 100), Some(points));
    // every 4th of 1001 rows of `e`
    let points = (0..=3000).step_by(12).map(|time| {
        let x = (time >= 100).then_some(time.min(2000) as f64);
        [x, some(time as f64)]
    });
    assert_eq!(joined("d", "e", (0, 3000), 300), Some(points.collect()));
    // of more than the number given every n-th, counted back from the newest
    for (max_points, kept) in [
        (10, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9][..]),
        (4, &[0, 3, 6, 9]),
        (3, &[1, 5, 9]),
        (1, &[9]),
        (0, &[]),
    ] {
        let points = kept.iter().map(|&k| [some(k as f64); 2]).collect();
        assert_eq!(
            joined("v", "v", (0, 99), max_points),
            Some(points),
            "{max_points}"
        );
    }
    // texts and paths not held have none
    for (x, y) in [("x", "s"), ("x", "z"), ("s", "y"), ("z", "y")] {
        assert_eq!(joined(x, y, (0, 9), 100), None, "{x} {y}");
    }
}

#[test]
fn the_first_trace_is_the_x_trace_unless_siblings_pair_up() {
    // verifies REQ_VIS_XY
    let xy = xy_of(&["a", "b", "c"]);
    assert_eq!(lines_of(&xy), [line("a", "b"), line("a", "c")]);

    let xy = xy_of(&[
        "heading",
        "one/pose.x",
        "one/pose.y",
        "two/pos/X",
        "two/pos/Y",
    ]);
    assert_eq!(
        lines_of(&xy),
        [
            line("one/pose.x", "heading"),
            line("one/pose.x", "one/pose.y"),
            line("two/pos/X", "two/pos/Y"),
        ]
    );
}

#[test]
fn newly_shown_traces_keep_the_axes_of_the_others() {
    // verifies REQ_VIS_XY
    let mut xy = xy_of(&["a", "b"]);
    // a y trace whose sibling x is already an x trace
    for path in ["c", "p.x", "p.y"] {
        xy.traces.insert(path.to_owned());
        xy.assign_axes(&MemoryStore::default());
    }
    assert_eq!(
        lines_of(&xy),
        [
            line("a", "b"),
            line("a", "c"),
            line("a", "p.x"),
            line("a", "p.y")
        ]
    );
    make_x(&mut xy, "p.x");
    xy.against.remove("p.y");
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(lines_of(&xy)[2], line("p.x", "p.y"));
}

#[test]
fn a_y_trace_checked_before_its_x_sibling_pairs_up_with_it() {
    // verifies REQ_VIS_XY
    let mut xy = xy_of(&["pose.y"]);
    assert_eq!(xy.xs, ["pose.y".to_owned()].into());
    xy.traces.insert("pose.x".to_owned());
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(lines_of(&xy), [line("pose.x", "pose.y")]);

    // also when it was plotted against another x trace
    let mut xy = xy_of(&["a", "pose.y"]);
    xy.traces.insert("pose.x".to_owned());
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(lines_of(&xy), [line("pose.x", "pose.y")]);

    // but not when other traces are plotted against it
    let mut xy = xy_of(&["a", "pose.y"]);
    xy.xs = ["pose.y".to_owned()].into();
    xy.against = [("a".to_owned(), "pose.y".to_owned())].into();
    assert_eq!(lines_of(&xy), [line("pose.y", "a")]);
    xy.traces.insert("pose.x".to_owned());
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(xy.against["a"], "pose.y");
    assert!(xy.xs.contains("pose.y"));
}

#[test]
fn showing_an_array_keeps_the_axes_of_the_traces() {
    // verifies REQ_VIS_XY_ARRAYS
    let mut xy = xy_of(&["p.x", "p.y", "rpm"]);
    make_x(&mut xy, "rpm");
    xy.against.insert("p.y".to_owned(), "rpm".to_owned());
    let lines = lines_of(&xy);
    let mut model = MemoryStore::default();
    append(
        &mut model.traces,
        0,
        "adc",
        Data::Array(vec![Data::Float(1.0); 4]),
    );
    xy.traces.insert("adc".to_owned());
    xy.assign_axes(&model);
    xy.traces.remove("adc");
    xy.assign_axes(&model);
    assert_eq!(lines_of(&xy), lines);
}

#[test]
fn the_colours_follow_the_axes_before_the_view_assigns_them() {
    // verifies REQ_VIS_XY
    let mut xy = xy_of(&["a"]);
    xy.traces.extend(["b".to_owned(), "c".to_owned()]);
    assert_eq!(xy.colored_paths(&MemoryStore::default()), ["b", "c"]);
    assert!(xy.against.is_empty(), "the view is unchanged");
}

#[test]
fn y_traces_of_a_gone_x_trace_move_to_another_one() {
    // verifies REQ_VIS_XY
    let mut xy = xy_of(&["a", "b", "p.x", "p.y"]);
    make_x(&mut xy, "a");
    xy.against.insert("b".to_owned(), "p.x".to_owned());
    xy.traces.remove("p.x");
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(lines_of(&xy), [line("a", "b"), line("a", "p.y")]);

    // without an x trace, the first trace takes its place
    xy.traces.remove("a");
    xy.assign_axes(&MemoryStore::default());
    assert_eq!(lines_of(&xy), [line("b", "p.y")]);
}

/// Puts the trace at `path` on the x axis, without a curve.
fn make_x(xy: &mut Xy, path: &str) {
    xy.against.remove(path);
    xy.xs.insert(path.to_owned());
}

#[test]
fn a_curve_takes_the_x_trace_chosen_or_swaps_with_the_trace_chosen() {
    // verifies REQ_VIS_XY_PROPS
    let store = MemoryStore::default();
    let mut xy = xy_of(&["a", "b", "c"]);
    assert_eq!(lines_of(&xy), [line("a", "b"), line("a", "c")]);
    // its own y trace swaps the axes of the curve, and of those it shares the x with
    xy.choose_x(("a", Some("b")), "b");
    assert_eq!(lines_of(&xy), [line("b", "a"), line("b", "c")]);
    // another y trace takes the place of the x trace
    xy.choose_y(("b", Some("a")), "c");
    assert_eq!(lines_of(&xy), [line("b", "a"), line("b", "c")]);
    xy.choose_x(("b", Some("c")), "a");
    assert_eq!(lines_of(&xy), [line("a", "b"), line("a", "c")]);

    // another x trace is taken as it is, which leaves the x trace before alone
    let mut xy = xy_of(&["a", "b", "c", "d"]);
    make_x(&mut xy, "c");
    xy.against.insert("d".to_owned(), "c".to_owned());
    xy.choose_x(("c", Some("d")), "a");
    assert_eq!(lines_of(&xy), [line("a", "b"), line("a", "d")]);
    assert_eq!(
        xy.axis_rows(),
        [
            ("a".to_owned(), Some("b".to_owned())),
            ("a".to_owned(), Some("d".to_owned())),
            ("c".to_owned(), None)
        ]
    );
    // the y trace chosen for an x trace alone moves to it
    xy.choose_y(("c", None), "d");
    assert_eq!(lines_of(&xy), [line("a", "b"), line("c", "d")]);
    xy.assign_axes(&store);
    assert_eq!(lines_of(&xy), [line("a", "b"), line("c", "d")]);
}

#[test]
fn a_y_trace_chosen_swaps_with_the_y_trace_of_the_curve() {
    // verifies REQ_VIS_XY_PROPS
    let mut xy = xy_of(&["a", "b", "c"]);
    make_x(&mut xy, "c");
    xy.against.insert("b".to_owned(), "c".to_owned());
    assert_eq!(lines_of(&xy), [line("c", "b")]);
    // an x trace, alone, takes the place of the y trace
    xy.choose_y(("c", Some("b")), "a");
    assert_eq!(lines_of(&xy), [line("c", "a")]);
    assert!(xy.xs.contains("b") && xy.xs.contains("c"));
    // the saved form keeps its shape
    let saved = serde_json::to_value(&xy).unwrap();
    assert_eq!(saved["against"], serde_json::json!({"a": "c"}));
}

#[test]
fn lines_are_named_after_the_parent_they_share() {
    // verifies REQ_VIS_XY
    assert_eq!(
        line_names(&[
            ("one/pose.x", "one/pose.y"),
            ("two/pose.x", "two/pose.y"),
            ("one/pose.x", "speed"),
        ]),
        ["one/pose", "two/pose", "speed"]
    );
    // two lines of one parent are named after their y traces
    assert_eq!(
        line_names(&[("pose.x", "pose.y"), ("pose.x", "pose.z"), ("x", "y")]),
        ["pose.y", "z", "y"]
    );
}

#[test]
fn the_trail_fades_towards_the_oldest_step() {
    // verifies REQ_VIS_XY_TRAIL
    assert_eq!(trail_opacity(0.0, 0, 8), 1.0);
    assert_eq!(trail_opacity(0.85, 7, 8), 1.0);
    assert!((trail_opacity(1.0, 0, 4) - 0.25).abs() < 1.0e-6);
    assert!((trail_opacity(0.5, 1, 4) - 0.75).abs() < 1.0e-6);
    // out of range in a layout file
    assert!(trail_opacity(2.0, 0, 4) > 0.0);
}

/// A transform showing plot coordinates as screen points, 1 per unit.
fn unit_transform() -> egui_plot::PlotTransform {
    egui_plot::PlotTransform::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0)),
        egui_plot::PlotBounds::from_min_max([0.0, 0.0], [100.0, 100.0]),
        egui::Vec2b::FALSE,
    )
}

#[test]
fn trail_steps_join_and_end_where_the_pattern_repeats() {
    // verifies REQ_VIS_XY_TRAIL
    let transform = unit_transform();
    let points: Vec<[f64; 2]> = (0..8).map(|i| [f64::from(i) * 3.0, 0.0]).collect();

    // without a pattern, the steps split the points evenly and share one point
    let lines = trail_lines(&points, 4, None, &transform);
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], [[0.0, 0.0], [3.0, 0.0], [6.0, 0.0]]);
    assert_eq!(lines[3], [[18.0, 0.0], [21.0, 0.0]]);

    // with a pattern of 5, the steps end at whole multiples of it
    let lines = trail_lines(&points, 4, Some(5.0), &transform);
    assert_eq!(lines.len(), 4);
    for pair in lines.windows(2) {
        let end = *pair[0].last().unwrap();
        assert_eq!(pair[1][0], end);
        let periods = end[0] / 5.0;
        assert!((periods - periods.round()).abs() < 1.0e-6, "{end:?}");
    }
    // the first step was to end after 2 points, at 3, so it ends at 5
    assert!((lines[0].last().unwrap()[0] - 5.0).abs() < 1.0e-6);
    assert_eq!(lines[3].last(), Some(&[21.0, 0.0]));
    // all points are drawn
    let drawn: usize = lines.iter().map(Vec::len).sum();
    assert_eq!(drawn, points.len() + 2 * (lines.len() - 1));
}

#[test]
fn a_gap_starts_the_pattern_and_a_pending_step_again() {
    // verifies REQ_VIS_XY_TRAIL
    let transform = unit_transform();
    let points = [
        [0.0, 0.0],
        [1.0, 0.0],
        [f64::NAN, 0.0],
        [7.0, 0.0],
        [9.0, 0.0],
    ];
    let lines = trail_lines(&points, 2, Some(5.0), &transform);
    assert_eq!(lines.len(), 2);
    // the step ends at the gap, before the length it was to end at
    assert_eq!(lines[0].len(), 3);
    assert_eq!(lines[0][..2], [[0.0, 0.0], [1.0, 0.0]]);
    assert!(!is_point(&lines[0][2]));
    assert_eq!(lines[1], [[7.0, 0.0], [9.0, 0.0]]);
}

#[test]
fn a_point_joined_to_one_step_is_not_drawn_again_as_a_dot() {
    // verifies REQ_VIS_XY_TRAIL
    // joined only before the step at 2 starts, lone at 4, joined only after 6
    let points = [0.0, 1.0, 2.0, f64::NAN, 4.0, f64::NAN, 6.0, 7.0].map(|x| [x, 0.0]);
    let lines = trail_lines(&points, 4, None, &unit_transform());
    // plot_lines draws a segment of one point as a dot
    let dots: Vec<f64> = (lines.iter())
        .flat_map(|line| line.split(|point| !is_point(point)))
        .filter(|segment| segment.len() == 1)
        .map(|segment| segment[0][0])
        .collect();
    assert_eq!(dots, [4.0]);
    assert_eq!(lines[0], [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]);
    assert_eq!(lines[3], [[6.0, 0.0], [7.0, 0.0]]);
}

#[test]
fn layouts_without_the_new_properties_fade_as_before() {
    // verifies REQ_VIS_XY_TRAIL
    let xy: Xy = serde_json::from_str(r#"{"traces": ["a", "b"]}"#).unwrap();
    assert_eq!(xy.fade, DEFAULT_FADE);
    assert_eq!(xy.points, ShowPoints::Auto);
    let json = serde_json::to_string(&xy).unwrap();
    assert!(!json.contains("line_styles"), "{json}");
}

/// A harness showing `xy` of an array trace `adc` of 32 elements and a float trace
/// `rpm`, both with two samples.
fn xy_harness(xy: Xy) -> egui_kittest::Harness<'static, ViewState<Xy>> {
    let mut model = MemoryStore::default();
    for (second, value) in [(0, 1.0), (1, 2.0)] {
        let timestamp = second * 1_000_000_000;
        let elements = (0..32).map(|i| Data::Float(value * f64::from(i))).collect();
        for (path, data) in [("adc", Data::Array(elements)), ("rpm", Data::Float(value))] {
            append(&mut model.traces, timestamp, path, data);
        }
    }
    view_harness(xy, model, egui::vec2(400.0, 300.0), false)
}

#[test]
fn a_single_array_is_plotted_over_its_indices() {
    // verifies REQ_VIS_EMPTY, REQ_VIS_XY_ARRAYS
    use egui_kittest::kittest::Queryable;

    let xy = Xy {
        traces: ["adc".to_owned()].into(),
        ..Xy::default()
    };
    let mut harness = xy_harness(xy);
    harness.run();
    let state = harness.state();
    assert_eq!(state.view.array_paths(&state.model), ["adc"]);
    assert!(harness.query_by_label_contains("Select").is_none());

    // a single trace that is no array is not enough
    let xy = Xy {
        traces: ["rpm".to_owned()].into(),
        ..Xy::default()
    };
    let mut harness = xy_harness(xy);
    harness.run();
    assert!(
        harness
            .state()
            .view
            .array_paths(&harness.state().model)
            .is_empty()
    );
    assert!(
        harness
            .query_by_label_contains("Check a second trace")
            .is_some()
    );
}

#[test]
fn axis_label_names_a_single_trace() {
    // verifies REQ_VIS_XY_PROPS
    assert_eq!(axis_label(&["x"], Some("m")), "x [m]");
    assert_eq!(axis_label(&["x", "y"], Some("m")), "[m]");
    assert_eq!(axis_label(&["x"], None), "x");
    assert_eq!(axis_label(&[], None), "");
}

#[test]
fn the_tooltips_of_points_and_elements() {
    // verifies REQ_VIS_TOOLTIP
    use super::super::tooltip::{Header, Label, Row, TraceName, Value};
    use crate::store::numbers::Number::{Float, Int, Null};
    let mut model = MemoryStore::default();
    for (path, unit) in [("pose.x", "m"), ("pose.y", "m"), ("adc", "V")] {
        model.traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            unit: unit.into(),
            ..Default::default()
        });
    }
    let tooltip = point_tooltip(&model, ("pose.x", "pose.y"), "pose", 0, [1.25, -0.5]);
    let name = TraceName {
        name: "pose".into(),
        path: "pose.y".into(),
        index: 0,
    };
    assert_eq!(tooltip.header, Some(Header::Trace(name)));
    assert_eq!(
        tooltip.groups,
        [vec![
            Row::new(Label::Weak("x".into()), [Value::text("1.25 m")]),
            Row::new(Label::Weak("y".into()), [Value::text("-0.5 m")]),
        ]]
    );

    let trace = |name: &str, index| {
        Label::Trace(TraceName {
            name: name.into(),
            path: name.into(),
            index,
        })
    };
    let arrays = [
        ("adc", "adc", vec![Float(0.5), Null]),
        ("b", "b", vec![Int(3)]),
    ];
    let tooltip = element_tooltip(&model, 1, &arrays);
    assert_eq!(tooltip.header, Some(Header::Text("[1]".into())));
    assert_eq!(
        tooltip.groups,
        [vec![Row::new(trace("adc", 0), [Value::faint("null")])]]
    );
    let tooltip = element_tooltip(&model, 0, &arrays);
    assert_eq!(
        tooltip.groups,
        [vec![
            Row::new(trace("adc", 0), [Value::text("0.5 V")]),
            Row::new(trace("b", 1), [Value::text("3")]),
        ]]
    );
}

#[test]
fn the_tooltips_of_points_and_elements_describe_the_trace() {
    // verifies REQ_META_LABELS, REQ_META_TOOLTIP
    use super::super::tooltip::{Footer, Value};
    use crate::store::numbers::Number::Float;
    let mut model = MemoryStore::default();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "pose.y".into(),
        description: "Lateral offset".into(),
        labels: [(1, "left".to_owned())].into(),
        ..Default::default()
    });
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "adc".into(),
        description: "Raw reading".into(),
        ..Default::default()
    });
    let tooltip = point_tooltip(&model, ("pose.x", "pose.y"), "pose", 0, [0.5, 1.0]);
    assert_eq!(
        tooltip.footer,
        Some(Footer {
            name: "y".into(),
            description: "Lateral offset".into()
        })
    );
    assert_eq!(
        tooltip.groups[0][1].values,
        [Value::text("left"), Value::faint("1")]
    );
    let one = [("adc", "adc", vec![Float(0.5)])];
    assert!(element_tooltip(&model, 0, &one).footer.is_some());
    let two = [one[0].clone(), ("b", "b", vec![Float(1.0)])];
    assert_eq!(element_tooltip(&model, 0, &two).footer, None);
}

#[test]
fn hovering_a_point_shows_the_trace_and_its_x_and_y() {
    // verifies REQ_VIS_TOOLTIP
    use egui_kittest::kittest::Queryable;

    let mut model = MemoryStore::default();
    for i in 0..10_201_u64 {
        for (path, value) in [("pose.x", i % 101), ("pose.y", i / 101)] {
            append(
                &mut model.traces,
                i * 1_000_000,
                path,
                Data::Float(value as f64),
            );
        }
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "pose.x".into(),
        unit: "m".into(),
        ..Default::default()
    });
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "pose.y".into(),
        unit: "m".into(),
        ..Default::default()
    });
    let xy = Xy {
        traces: ["pose.x".to_owned(), "pose.y".to_owned()].into(),
        ..Xy::default()
    };
    let mut harness = view_harness(xy, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    hover_tooltip(&mut harness, egui::pos2(200.0, 150.0));
    let texts: Vec<String> = super::super::tooltip::shown_texts(&harness)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    for name in ["pose", "x", "y"] {
        assert!(texts.iter().any(|text| text == name), "{name} in {texts:?}");
    }
    assert_eq!(
        texts.iter().filter(|t| t.ends_with(" m")).count(),
        2,
        "{texts:?}"
    );
    assert!(harness.query_by_label_contains(" = ").is_none());
}

#[test]
fn hovering_arrays_shows_the_element_under_the_pointer() {
    // verifies REQ_VIS_TOOLTIP, REQ_VIS_XY_ARRAYS
    use egui_kittest::kittest::Queryable;

    let xy = Xy {
        traces: ["adc".to_owned()].into(),
        ..Xy::default()
    };
    let mut harness = xy_harness(xy);
    harness.run();
    hover_tooltip(&mut harness, egui::pos2(200.0, 150.0));
    let texts: Vec<String> = super::super::tooltip::shown_texts(&harness)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    let index: usize = texts[0]
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
        .and_then(|text| text.parse().ok())
        .unwrap_or_else(|| panic!("{texts:?}"));
    assert!(index < 32, "{texts:?}");
    assert!(texts.iter().any(|text| text == "adc"), "{texts:?}");
    let value = (2 * index).to_string();
    assert!(texts.contains(&value), "{value} in {texts:?}");
    assert!(harness.query_by_label_contains(" = ").is_none());
}

#[test]
fn arrays_of_two_columns_or_two_rows_are_pairs_of_x_and_y() {
    // verifies REQ_VIS_XY_ARRAYS
    let numbers: Vec<Number> = (0..6).map(|i| Number::Float(f64::from(i))).collect();
    let cases: [(&[usize], Vec<[f64; 2]>); 5] = [
        (&[3, 2], vec![[0.0, 1.0], [2.0, 3.0], [4.0, 5.0]]),
        (&[2, 3], vec![[0.0, 3.0], [1.0, 4.0], [2.0, 5.0]]),
        // two columns win over two rows
        (&[2, 2], vec![[0.0, 1.0], [2.0, 3.0]]),
        (&[6], (0..6).map(|i| [f64::from(i), f64::from(i)]).collect()),
        // no sample at the cursor
        (&[3, 2], vec![]),
    ];
    for (shape, points) in cases {
        let len = if points.is_empty() {
            0
        } else {
            shape.iter().product()
        };
        assert_eq!(array_points(shape, &numbers[..len]), points, "{shape:?}");
    }
    // other 2D arrays are not shown apart
    assert!(pairs(&[3, 3]).is_none());
    assert!(pairs(&[2, 2, 2]).is_none());
}

/// The centres of the marked points of the curve `line` in `harness`, in their order.
fn marks(harness: &egui_kittest::Harness<'_, ViewState<Xy>>, line: usize) -> Vec<egui::Pos2> {
    let color = theme::trace_color(&harness.ctx.global_style().visuals, line);
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Circle(circle)
                if circle.fill == color && circle.radius == POINT_RADIUS =>
            {
                Some(circle.center)
            }
            _ => None,
        })
        .collect()
}

/// The texts of the tooltip `harness` shows.
fn texts(harness: &egui_kittest::Harness<'_, ViewState<Xy>>) -> Vec<String> {
    (super::super::tooltip::shown_texts(harness).into_iter())
        .map(|(text, _)| text)
        .collect()
}

#[test]
fn an_array_of_pairs_is_plotted_and_hovered_as_points() {
    // verifies REQ_VIS_TOOLTIP, REQ_VIS_XY_ARRAYS
    // `path` of two rows, x then y, with the points (0, 5), (10, 30) and (20, 15),
    // and a 1D array `adc` checked with it, in two samples
    let floats = |values: [f64; 3]| Data::Array(values.map(Data::Float).to_vec());
    let path = Data::Array(vec![floats([0.0, 10.0, 20.0]), floats([5.0, 30.0, 15.0])]);
    let adc = Data::Array([1.0, 2.0, 3.0, 4.0].map(Data::Float).to_vec());
    let mut model = MemoryStore::default();
    for second in 0..2 {
        let timestamp = second * 1_000_000_000;
        append(&mut model.traces, timestamp, "path", path.clone());
        append(&mut model.traces, timestamp, "adc", adc.clone());
    }
    let xy = Xy {
        traces: ["adc".to_owned(), "path".to_owned()].into(),
        points: ShowPoints::Always,
        ..Xy::default()
    };
    assert_eq!(xy.array_paths(&model), ["adc", "path"]);
    let curves = [
        vec![[0.0, 1.0], [1.0, 2.0], [2.0, 3.0], [3.0, 4.0]],
        vec![[0.0, 5.0], [10.0, 30.0], [20.0, 15.0]],
    ];
    assert_eq!(
        xy.axis_ranges(&model, &["adc", "path"], &curves),
        [Some((0.0, 20.0)), Some((1.0, 30.0))]
    );
    // the x axis is named after the pairs only
    assert_eq!(xy.automatic_labels(&model, &["adc", "path"])[0], "path");
    let mut harness = view_harness(xy, model, egui::vec2(400.0, 300.0), false);
    harness.run();

    let at = marks(&harness, 1)[1];
    hover_tooltip(&mut harness, at);
    let shown = texts(&harness);
    assert_eq!(shown[0], "path [1]", "{shown:?}");
    for text in ["x", "10", "y", "30"] {
        assert!(
            shown.iter().any(|shown| shown == text),
            "{text} in {shown:?}"
        );
    }

    // an element of the 1D array has no x: its index is in the header
    harness.hover_at(egui::pos2(0.0, 0.0));
    harness.run();
    let at = marks(&harness, 0)[2];
    hover_tooltip(&mut harness, at);
    let shown = texts(&harness);
    assert_eq!(shown[0], "adc [2]", "{shown:?}");
    assert!(!shown.iter().any(|shown| shown == "x"), "{shown:?}");
    assert!(shown.iter().any(|shown| shown == "3"), "{shown:?}");
}

#[test]
fn the_tooltip_of_a_point_writes_integers_in_full_and_bools_as_such() {
    // verifies REQ_VIS_TOOLTIP
    let (x, y) = (Data::Int(1_234_567), Data::Int(2_345_678));
    let pair = Data::Array(vec![Data::Array(vec![x.clone(), y.clone()])]);
    let cases = [
        (vec![("x", x.clone()), ("y", y)], ["1234567", "2345678"]),
        (vec![("x", x), ("y", Data::Bool(true))], ["1234567", "true"]),
        (vec![("path", pair)], ["1234567", "2345678"]),
    ];
    for (samples, values) in cases {
        let xy = Xy {
            points: ShowPoints::Always,
            ..xy_of(&samples.iter().map(|&(path, _)| path).collect::<Vec<_>>())
        };
        let mut model = MemoryStore::default();
        for (path, data) in samples {
            append(&mut model.traces, 1, path, data);
        }
        let mut harness = view_harness(xy, model, egui::vec2(400.0, 300.0), false);
        harness.run();
        let at = marks(&harness, 0)[0];
        hover_tooltip(&mut harness, at);
        let shown = texts(&harness);
        for value in values {
            assert!(shown.iter().any(|text| text == value), "{value}: {shown:?}");
        }
    }
}

#[test]
fn an_infinite_value_is_a_gap_and_no_end_of_the_axes() {
    // verifies REQ_LIB_QUERY_SELECTORS
    let y = |i: u32| if i == 4 { f64::INFINITY } else { f64::from(i) };
    let pair = |i: u32| Data::Array([f64::from(i), y(i)].map(Data::Float).to_vec());
    for paths in [&["x", "y"][..], &["path"]] {
        let mut model = MemoryStore::default();
        for i in 0..10 {
            let time = u64::from(i) * 1_000_000;
            append(&mut model.traces, time, "x", Data::Float(f64::from(i)));
            append(&mut model.traces, time, "y", Data::Float(y(i)));
        }
        let path = Data::Array((0..10).map(pair).collect());
        append(&mut model.traces, 0, "path", path);
        let xy = Xy {
            fade: 0.0,
            ..xy_of(paths)
        };
        let mut harness = view_harness(xy, model, egui::vec2(400.0, 300.0), false);
        harness.run();
        let painted = painted_curve(&harness, 0);
        let [(before, plot), (after, _)] = painted.lines[..] else {
            panic!("two lines in {painted:?}");
        };
        // from 0 to 9 on both axes
        let line = before.union(after);
        assert!(line.width() > 0.8 * plot.width(), "{painted:?}");
        assert!(line.height() > 0.8 * plot.height(), "{painted:?}");
    }
}

#[test]
fn the_x_axis_of_pairs_leaves_out_the_range_of_an_array_over_its_index() {
    // verifies REQ_META_FIT_XY, REQ_VIS_XY_ARRAYS
    let floats = |values: [f64; 2]| Data::Array(values.map(Data::Float).to_vec());
    let mut model = MemoryStore::default();
    let path = Data::Array(vec![floats([-1.0, 5.0]), floats([1.0, 9.0])]);
    append(&mut model.traces, 1, "path", path);
    append(&mut model.traces, 1, "adc", floats([7.0, 8.0]));
    for (path, min, max) in [("adc", 0.0, 4095.0), ("path", -2.0, 2.0)] {
        model.traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            range: Some(proto::ExpectedRange { min, max }),
            ..Default::default()
        });
    }
    let curves = [vec![[0.0, 7.0], [1.0, 8.0]], vec![[-1.0, 5.0], [1.0, 9.0]]];
    assert_eq!(
        Xy::default().axis_ranges(&model, &["adc", "path"], &curves),
        [Some((-2.0, 2.0)), Some((-2.0, 4095.0))]
    );
}

#[test]
fn the_axes_fit_the_declared_ranges_with_expected() {
    // verifies REQ_META_FIT_XY
    let mut model = MemoryStore::default();
    for (timestamp, x, y, z) in [(1, 0.0, 2.0, 1.0), (2, 0.5, 3.0, 12.0)] {
        for (path, value) in [("x", x), ("y", y), ("z", z)] {
            append(&mut model.traces, timestamp, path, Data::Float(value));
        }
    }
    for (path, min, max) in [("x", -1.0, 1.0), ("z", 0.0, 10.0)] {
        model.traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            range: Some(proto::ExpectedRange { min, max }),
            ..Default::default()
        });
    }
    let mut xy = Xy {
        traces: ["x", "y", "z"].map(str::to_owned).into(),
        xs: ["x".to_owned()].into(),
        against: [("y", "x"), ("z", "x")]
            .map(|(y, x)| (y.to_owned(), x.to_owned()))
            .into(),
        ..Xy::default()
    };
    assert_eq!(
        xy.axis_ranges(&model, &[], &[]),
        [Some((-1.0, 1.0)), Some((0.0, 12.0))]
    );
    xy.fit = Fit::Values;
    assert_eq!(
        xy.axis_ranges(&model, &[], &[]),
        [Some((0.0, 0.5)), Some((1.0, 12.0))]
    );
}

#[test]
fn xy_plots_saved_before_the_new_properties_load_to_the_same_picture() {
    // verifies REQ_VIS_RANGE, REQ_VIS_XY_PROPS
    let old: Xy =
        serde_json::from_str(r#"{"traces": ["p.x", "p.y"], "equal_axes": true}"#).unwrap();
    // the legend stays at the top right, the axes fit, the lines keep their width
    assert_eq!(old.legend, LegendPlacement::TopRight);
    assert_eq!(
        (old.x_range, old.y_range),
        (Ends::default(), Ends::default())
    );
    assert_eq!((old.x_label.as_str(), old.y_label.as_str()), ("", ""));
    assert_eq!(old.line_width, 1.5);
    // new views have the legend in the title row, as plots do
    assert_eq!(Xy::default().legend, LegendPlacement::Title);
    let set = Xy {
        x_range: Ends {
            min: Some(-1.0),
            max: None,
        },
        y_label: "height".to_owned(),
        legend: LegendPlacement::BottomLeft,
        line_width: 3.0,
        ..xy_of(&["p.x", "p.y"])
    };
    let json = serde_json::to_string(&set).unwrap();
    let loaded: Xy = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_string(&loaded).unwrap(), json);
}

#[test]
fn an_axis_is_set_only_by_ends_in_order() {
    // verifies REQ_VIS_RANGE
    let fitted = Some((0.0, 10.0));
    assert_eq!(Ends::default().pinned(fitted), None);
    let min = Ends {
        min: Some(2.0),
        max: None,
    };
    assert_eq!(min.pinned(fitted), Some((2.0, 10.0)));
    assert_eq!(Ends::fixed((5.0, 1.0)).pinned(fitted), None);
    assert_eq!(min.pinned(None), None);
}

#[test]
fn the_legend_goes_to_a_corner_without_a_title_row() {
    // verifies REQ_VIS_XY_PROPS
    assert_eq!(LegendPlacement::Title.corner(true), None);
    let corner = LegendPlacement::Title.corner(false);
    assert_eq!(corner, Some(egui_plot::Corner::RightTop));
    assert_eq!(LegendPlacement::Hidden.corner(false), None);
}

/// A harness showing `xy` of the curves `a` (`a.x` = `a.y` = i) and `b` (`b.x` = i,
/// `b.y` = 2 i), each of `count` points one millisecond apart.
fn curves_harness(xy: Xy, count: u32) -> egui_kittest::Harness<'static, ViewState<Xy>> {
    let mut model = MemoryStore::default();
    for i in 0..count {
        let value = f64::from(i);
        for (path, value) in [
            ("a.x", value),
            ("a.y", value),
            ("b.x", value),
            ("b.y", 2.0 * value),
        ] {
            append(
                &mut model.traces,
                u64::from(i) * 1_000_000,
                path,
                Data::Float(value),
            );
        }
    }
    let mut harness = view_harness(xy, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    harness
}

/// What a harness paints in the colour of the curve `index`.
#[derive(Debug, Default)]
struct PaintedCurve {
    /// The bounds of each solid line, with the rect it is clipped to, the plot.
    lines: Vec<(egui::Rect, egui::Rect)>,
    /// The dashes of dashed lines.
    dashes: usize,
    /// The marked points.
    marks: usize,
}

fn painted_curve(harness: &egui_kittest::Harness<'_, ViewState<Xy>>, index: usize) -> PaintedCurve {
    let color = theme::trace_color(&harness.ctx.global_style().visuals, index);
    let mut painted = PaintedCurve::default();
    for clipped in &harness.output().shapes {
        match &clipped.shape {
            egui::Shape::Path(path)
                if path.stroke.color == egui::epaint::ColorMode::Solid(color) =>
            {
                let bounds = egui::Rect::from_points(&path.points);
                painted.lines.push((bounds, clipped.clip_rect));
            }
            egui::Shape::LineSegment { stroke, .. } if stroke.color == color => painted.dashes += 1,
            egui::Shape::Circle(circle)
                if circle.fill == color && circle.radius == POINT_RADIUS =>
            {
                painted.marks += 1;
            }
            _ => {}
        }
    }
    painted
}

#[test]
fn equal_axes_give_a_unit_the_same_length_on_both() {
    // verifies REQ_VIS_XY_EQUAL
    assert!(!Xy::default().equal_axes);
    for equal_axes in [false, true] {
        let xy = Xy {
            traces: ["a.x", "a.y"].map(str::to_owned).into(),
            equal_axes,
            fade: 0.0,
            ..Xy::default()
        };
        let harness = curves_harness(xy, 10);
        let painted = painted_curve(&harness, 0);
        let [(line, plot)] = painted.lines[..] else {
            panic!("one line in {painted:?}");
        };
        // the plot is not square, the line runs from (0, 0) to (9, 9)
        assert!(plot.width() > plot.height() * 1.1, "{plot:?}");
        if equal_axes {
            assert!(
                (line.width() - line.height()).abs() < 1.0,
                "{line:?} in {plot:?}"
            );
        } else {
            // each axis fits its range: the line spans the same part of both
            let (x, y) = (line.width() / plot.width(), line.height() / plot.height());
            assert!(x > 0.8 && (x - y).abs() < 0.02, "{line:?} in {plot:?}");
        }
    }
}

#[test]
fn points_are_marked_as_chosen_and_always_without_a_line() {
    // verifies REQ_VIS_XY_LINES
    // the points, the line style of a, the number of points, whether they are marked
    let rows = [
        (ShowPoints::Always, LineStyle::Solid, 100, true),
        (ShowPoints::Never, LineStyle::Solid, 10, false),
        // 10 points are far enough apart in a plot about 350 points wide, 100 are not
        (ShowPoints::Auto, LineStyle::Solid, 10, true),
        (ShowPoints::Auto, LineStyle::Solid, 100, false),
        (ShowPoints::Never, LineStyle::None, 10, true),
    ];
    for (points, style, count, marked) in rows {
        let mut xy = Xy {
            traces: ["a.x", "a.y"].map(str::to_owned).into(),
            points,
            fade: 0.0,
            ..Xy::default()
        };
        xy.line_styles.set("a.y", style);
        let painted = painted_curve(&curves_harness(xy, count), 0);
        let expected = if marked { count as usize } else { 0 };
        assert_eq!(painted.marks, expected, "{points:?} {style:?} {count}");
        assert_eq!(
            painted.lines.is_empty(),
            style == LineStyle::None,
            "{painted:?}"
        );
    }
}

#[test]
fn a_line_style_is_drawn_for_its_curve_only() {
    // verifies REQ_VIS_XY_LINES
    let mut xy = Xy {
        traces: ["a.x", "a.y", "b.x", "b.y"].map(str::to_owned).into(),
        fade: 0.0,
        ..Xy::default()
    };
    xy.line_styles.set("b.y", LineStyle::Dashed);
    let harness = curves_harness(xy, 10);
    let (a, b) = (painted_curve(&harness, 0), painted_curve(&harness, 1));
    assert!(a.lines.len() == 1 && a.dashes == 0, "{a:?}");
    assert!(b.lines.is_empty() && b.dashes > 1, "{b:?}");
}

#[test]
fn fade_is_disabled_while_arrays_are_shown() {
    // verifies REQ_VIS_XY_ARRAYS
    use crate::widgets::view::tests::properties_harness;
    use crate::widgets::view::{Plots, View, ViewKind};
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut model = MemoryStore::default();
    append(
        &mut model.traces,
        0,
        "adc",
        Data::Array(vec![Data::Float(1.0); 4]),
    );
    for path in ["p.x", "p.y"] {
        append(&mut model.traces, 0, path, Data::Float(1.0));
    }
    let mut view = View::new(ViewType::Xy, "XY".to_owned());
    let ViewKind::Xy(xy) = &mut view.kind else {
        unreachable!("an XY view")
    };
    xy.traces = ["adc", "p.x", "p.y"].map(str::to_owned).into();
    let mut harness = properties_harness(model, view, Plots::default());
    let fade_disabled = |harness: &egui_kittest::Harness<'_, View>| {
        let fade = harness.get_by(|node| {
            node.role() == egui::accesskit::Role::SpinButton
                && node.numeric_value() == Some(f64::from(DEFAULT_FADE * 100.0))
        });
        fade.accesskit_node().is_disabled()
    };
    assert!(fade_disabled(&harness));
    if let ViewKind::Xy(xy) = &mut harness.state_mut().kind {
        xy.traces.remove("adc");
    }
    harness.run();
    assert!(!fade_disabled(&harness));
}
