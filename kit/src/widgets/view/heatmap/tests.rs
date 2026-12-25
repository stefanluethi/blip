use super::*;
use crate::store::MemoryStore;
use crate::store::numbers::DisplayFormat;
use crate::store::testing::{Asked, Recorded, append};
use crate::widgets::testing::{
    ViewState, double_click, drag, harness_builder, hover_tooltip, view_harness,
};
use crate::widgets::view::tooltip::Value;
use egui_kittest::kittest::Queryable;
use proto::Data;

#[test]
fn colors_follow_the_scale() {
    // verifies REQ_VIS_HEATMAP_SCALE
    assert_eq!(color_of(0.0, (0.0, 1.0)), COLOR_MAP[0]);
    assert_eq!(color_of(1.0, (0.0, 1.0)), COLOR_MAP[8]);
    assert_eq!(color_of(5.0, (0.0, 1.0)), COLOR_MAP[8]);
    assert_eq!(color_of(0.5, (0.0, 1.0)), COLOR_MAP[4]);
    assert_eq!(color_of(f64::NAN, (0.0, 1.0)), Color32::TRANSPARENT);
    assert_eq!(color_of(3.0, (3.0, 3.0)), COLOR_MAP[4]);
}

#[test]
fn value_range_skips_nulls_and_infinite_values() {
    // verifies REQ_META_HEATMAP
    assert_eq!(value_range(&[f64::NAN, 2.0, -1.0]), Some((-1.0, 2.0)));
    assert_eq!(value_range(&[f64::NAN]), None);
    let infinite = [f64::NEG_INFINITY, 1.0, f64::INFINITY, 3.0];
    assert_eq!(value_range(&infinite), Some((1.0, 3.0)));
}

/// A harness showing a heatmap in `mode` of one sample of an array of `rows` rows of
/// `columns` elements, or one of `columns` elements without rows, each of them 7.25.
fn uniform_harness(
    rows: Option<usize>,
    columns: usize,
    mode: ArrayMode,
) -> egui_kittest::Harness<'static, ViewState<Heatmap>> {
    let row = Data::Array(vec![Data::Float(7.25); columns]);
    let data = match rows {
        Some(rows) => Data::Array(vec![row; rows]),
        None => row,
    };
    let mut model = MemoryStore::default();
    append(&mut model.traces, 1_000_000_000, "a", data);
    let heatmap = Heatmap {
        traces: ["a".to_owned()].into(),
        mode,
        ..Heatmap::default()
    };
    let mut harness = view_harness(heatmap, model, egui::vec2(400.0, 300.0), false);
    harness.run();
    harness
}

#[test]
fn an_array_longer_than_a_texture_says_so_and_makes_none() {
    // verifies REQ_VIS_HEATMAP
    // a texture of the harness has at most 2048 pixels on a side
    let elements = "a has more than 2048 elements: set Show to At cursor";
    let sides = "a has more than 2048 rows or columns";
    let cases = [
        (None, 3000, ArrayMode::OverTime, Some(elements)),
        (None, 3000, ArrayMode::AtCursor, None),
        (Some(2), 3000, ArrayMode::OverTime, Some(sides)),
        (Some(3000), 2, ArrayMode::AtCursor, Some(sides)),
    ];
    for (rows, columns, mode, hint) in cases {
        let harness = uniform_harness(rows, columns, mode);
        let texts = painted_texts(&harness);
        let shown = (texts.iter())
            .map(|(text, ..)| text.as_str())
            .find(|text| text.contains("has more than"));
        assert_eq!(shown, hint, "{rows:?} {columns}");
        assert!(harness.state().view.texture.is_none(), "{rows:?} {columns}");
    }
}

#[test]
fn a_grid_lays_out_the_values_of_the_cells_in_sight_only() {
    // verifies REQ_VIS_HEATMAP_ZOOM
    let mut harness = uniform_harness(Some(100), 100, ArrayMode::OverTime);
    let (_, frame) = grid_rect(&harness);
    let cell = |harness: &_| grid_rect(harness).0.width() / 100.0;
    while f64::from(cell(&harness)) < MIN_LABELLED_CELL_WIDTH {
        super::super::scroll_wheel(&mut harness, frame.center(), 100.0);
    }
    let (grid, _) = grid_rect(&harness);
    let in_sight = |low: f32, frame: egui::Rangef| {
        let centre = |index: u8| low + (f32::from(index) + 0.5) * cell(&harness);
        (0..100)
            .filter(|&index| frame.contains(centre(index)))
            .count()
    };
    let (columns, rows) = (
        in_sight(grid.left(), frame.x_range()),
        in_sight(grid.top(), frame.y_range()),
    );
    assert!(columns > 1 && rows > 1, "{columns} {rows}");
    let values = (painted_texts(&harness).iter())
        .filter(|(text, pos, _)| text == "7.25" && pos.x < 400.0 - COLOR_BAR_WIDTH)
        .count();
    // those cut off at the edges too
    assert!(
        (columns * rows..=(columns + 2) * (rows + 2)).contains(&values),
        "{values} for {columns} × {rows}"
    );
}

fn frame_store() -> MemoryStore {
    let mut store = MemoryStore::default();
    for (second, elements) in [(1, [1.0, 2.0]), (3, [3.0, 4.0])] {
        append(
            &mut store.traces,
            second * 1_000_000_000,
            "a",
            Data::Array(elements.iter().copied().map(Data::Float).collect()),
        );
    }
    store
}

#[test]
fn over_time_holds_each_sample_until_the_next() {
    // verifies REQ_LIB_QUERY_BUCKETS, REQ_LIB_QUERY_FILL, REQ_LIB_QUERY_SELECTORS
    // verifies REQ_VIS_HEATMAP, REQ_VIS_HEATMAP_MODE
    let mut store = frame_store();
    // columns centered at 0.5, 1.5, ... 5.5 seconds
    let grid = |store: &MemoryStore| over_time(store, "a", 2, (0.0, 6.0), 4.0, 6, 0);
    let bits = |values: &[f64]| {
        values
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>()
    };
    let nan = f64::NAN;
    // element 1 is the top row
    let shown = grid(&store);
    assert_eq!(bits(&shown[..6]), bits(&[nan, 2.0, 2.0, 4.0, nan, nan]));
    assert_eq!(bits(&shown[6..]), bits(&[nan, 1.0, 1.0, 3.0, nan, nan]));
    // from after the first sample: the first column holds it, from 2.5 s
    let shown = over_time(&store, "a", 2, (2.0, 6.0), 4.0, 4, 0);
    assert_eq!(bits(&shown[..4]), bits(&[2.0, 4.0, nan, nan]));
    assert_eq!(bits(&shown[4..]), bits(&[1.0, 3.0, nan, nan]));

    // an element null in the sample current at a column shows none, not the value
    // before it, also where that sample holds on into the next column
    let elements = Data::Array(vec![Data::Float(5.0), Data::Null]);
    append(&mut store.traces, 1_200_000_000, "a", elements);
    let shown = grid(&store);
    assert_eq!(bits(&shown[..6]), bits(&[nan, nan, nan, 4.0, nan, nan]));
    assert_eq!(bits(&shown[6..]), bits(&[nan, 5.0, 5.0, 3.0, nan, nan]));
}

#[test]
fn the_bands_are_asked_for_again_only_when_they_change() {
    // verifies REQ_VIS_HEATMAP
    let store = Recorded {
        memory: frame_store(),
        ..Recorded::default()
    };
    let heatmap = Heatmap {
        traces: ["a".to_owned()].into(),
        ..Heatmap::default()
    };
    let mut harness = harness_builder(egui::vec2(400.0, 300.0)).build_ui_state(
        |ui, (heatmap, store, time): &mut (Heatmap, Recorded, TimeRange)| {
            time.update(store, 0.0);
            let mut invoker = Default::default();
            heatmap.view(ui, &mut ViewContext::new(store, time, &mut invoker));
        },
        (heatmap, store, TimeRange::default()),
    );
    let asked = |harness: &egui_kittest::Harness<'_, (Heatmap, Recorded, TimeRange)>| {
        let asked = harness.state().1.asked.borrow();
        let bands = asked.iter().filter(|asked| matches!(asked, Asked::M4(..)));
        bands.count()
    };
    harness.run_steps(5);
    assert_eq!(asked(&harness), 1);
    // the sample at the end of the window, 3 and 4 at 3 s, is in no column yet
    assert_eq!(harness.state().0.fitted_range, Some((1.0, 2.0)));
    let traces = &mut harness.state_mut().1.memory.traces;
    let elements = Data::Array(vec![Data::Null; 2]);
    append(traces, 4_000_000_000, "a", elements);
    harness.run_steps(5);
    assert_eq!(asked(&harness), 2);
    assert_eq!(harness.state().0.fitted_range, Some((1.0, 4.0)));
}

#[test]
fn the_tooltips_of_bands_cells_and_elements() {
    // verifies REQ_META_TOOLTIP, REQ_VIS_TOOLTIP
    use super::super::tooltip::Footer;
    use crate::widgets::time::TimeBase;
    let mut store = frame_store();
    for path in ["a", "thermal/frame"] {
        store.traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            description: "Thermal frame".into(),
            ..Default::default()
        });
    }
    let written = Written {
        format: DisplayFormat::Default,
        unit: Some("°C"),
        labels: None,
    };
    // the footer names the trace and describes it, if it has a description
    let footer = Some(Footer {
        name: "frame".into(),
        description: "Thermal frame".into(),
    });
    let described = (&store as &dyn Store, "thermal/frame");
    let tooltip = band_tooltip(&store, "a", written, TimeBase::SinceBoot, 2_000_000_000, 1);
    assert_eq!(
        tooltip.footer.map(|footer| footer.description),
        Some("Thermal frame".into())
    );
    assert_eq!(tooltip.header, Some(Header::Text("0:00:02.000".into())));
    assert_eq!(
        tooltip.groups,
        [vec![Row::new(
            Label::Weak("[1]".into()),
            [Value::text("2 °C")]
        )]]
    );
    let tooltip = band_tooltip(&store, "a", written, TimeBase::SinceBoot, 500_000_000, 0);
    assert_eq!(tooltip.groups[0][0].values, [Value::missing()]);

    let tooltip = value_tooltip(
        described,
        written,
        "[1][2]".into(),
        Label::Weak("frame".into()),
        Some(Number::Float(21.5)),
    );
    assert_eq!(tooltip.footer, footer);
    assert_eq!(tooltip.header, Some(Header::Text("[1][2]".into())));
    assert_eq!(
        tooltip.groups,
        [vec![Row::new(
            Label::Weak("frame".into()),
            [Value::text("21.5 °C")]
        )]]
    );
    let tooltip = value_tooltip(
        described,
        written,
        "[1][2]".into(),
        Label::Weak("frame".into()),
        Some(Number::Null),
    );
    assert_eq!(tooltip.groups[0][0].values, [Value::faint("null")]);

    let label = Label::Trace(TraceName::new("frame", "thermal/frame", 0));
    let value = Some(Number::Float(0.5));
    let tooltip = value_tooltip(described, written, "[3]".into(), label, value);
    assert_eq!(tooltip.footer, footer);
    assert_eq!(tooltip.header, Some(Header::Text("[3]".into())));
    let trace = TraceName {
        name: "frame".into(),
        path: "thermal/frame".into(),
        index: 0,
    };
    assert_eq!(
        tooltip.groups,
        [vec![Row::new(Label::Trace(trace), [Value::text("0.5 °C")])]]
    );
    let tooltip = value_tooltip(
        (&store, "frame"),
        written,
        "[1][2]".into(),
        Label::Weak("frame".into()),
        Some(Number::Null),
    );
    assert_eq!(tooltip.footer, None);
}

/// A harness showing a heatmap of the trace `frame` (1D, `[0, 1, 2, 3]` V every second
/// to 40 s) or `grid` (2D, 3 × 3 of 10 * row + column °C at 0 and 1 s).
fn heatmap_harness(
    path: &str,
    mode: ArrayMode,
) -> egui_kittest::Harness<'static, ViewState<Heatmap>> {
    let mut model = crate::store::MemoryStore::default();
    for second in 0..=40 {
        append(
            &mut model.traces,
            second * 1_000_000_000,
            "frame",
            Data::Array((0..4).map(|i| Data::Float(f64::from(i))).collect()),
        );
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "frame".into(),
        unit: "V".into(),
        ..Default::default()
    });
    for second in 0..2 {
        append(
            &mut model.traces,
            second * 1_000_000_000,
            "grid",
            Data::Array(
                (0..3)
                    .map(|r| {
                        Data::Array((0..3).map(|c| Data::Float(f64::from(10 * r + c))).collect())
                    })
                    .collect(),
            ),
        );
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "grid".into(),
        unit: "°C".into(),
        ..Default::default()
    });
    let heatmap = Heatmap {
        traces: [path.to_owned()].into(),
        mode,
        ..Heatmap::default()
    };
    view_harness(heatmap, model, egui::vec2(400.0, 300.0), false)
}

/// The texts of the tooltip after hovering the middle of the heatmap.
fn hovered_texts(harness: &mut egui_kittest::Harness<'static, ViewState<Heatmap>>) -> Vec<String> {
    harness.run();
    hover_tooltip(harness, egui::pos2(200.0, 150.0));
    super::super::tooltip::shown_texts(harness)
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

#[test]
fn hovering_a_heatmap_shows_the_framed_tooltip() {
    // verifies REQ_VIS_TOOLTIP
    let index_of = |texts: &[String]| {
        texts
            .iter()
            .find_map(|text| {
                let index: usize = text.strip_prefix('[')?.strip_suffix(']')?.parse().ok()?;
                (index < 4).then_some(index)
            })
            .unwrap_or_else(|| panic!("an [i] in {texts:?}"))
    };

    let texts = hovered_texts(&mut heatmap_harness("frame", ArrayMode::OverTime));
    let i = index_of(&texts);
    assert!(texts.contains(&format!("{i} V")), "{texts:?}");
    assert!(texts[0].starts_with("0:00:"), "{texts:?}");

    let mut harness = heatmap_harness("frame", ArrayMode::AtCursor);
    let texts = hovered_texts(&mut harness);
    assert!(harness.query_by_label_contains(" = ").is_none());
    let i = index_of(&texts);
    assert_eq!(texts[0], format!("[{i}]"));
    assert_eq!(texts[1], "frame");
    assert_eq!(texts[2], format!("{i} V"));

    let texts = hovered_texts(&mut heatmap_harness("grid", ArrayMode::OverTime));
    let cell = texts
        .iter()
        .find_map(|text| {
            let (row, column) = text
                .strip_prefix('[')?
                .strip_suffix(']')?
                .split_once("][")?;
            Some((row.parse::<usize>().ok()?, column.parse::<usize>().ok()?))
        })
        .unwrap_or_else(|| panic!("a [r][c] in {texts:?}"));
    assert!(cell.0 < 3 && cell.1 < 3);
    let value = format!("{} °C", 10 * cell.0 + cell.1);
    assert!(texts.contains(&value), "{texts:?}");
}

#[test]
fn each_end_of_the_colour_scale_is_set_alone_and_wrong_ends_are_left_out() {
    // verifies REQ_META_HEATMAP, REQ_VIS_RANGE
    let mut heatmap = Heatmap {
        expected: Some((0.0, 100.0)),
        fitted_range: Some((3.0, 7.0)),
        ..Heatmap::default()
    };
    heatmap.value_range.min = Some(10.0);
    assert_eq!(heatmap.shown_range(), (10.0, 100.0));
    heatmap.value_range.max = Some(50.0);
    assert_eq!(heatmap.shown_range(), (10.0, 50.0));
    // a Min past the Max fits the values again, as the properties mark it
    heatmap.value_range.min = Some(60.0);
    assert_eq!(heatmap.shown_range(), (0.0, 100.0));
    let [min, max] = heatmap.value_range.problems(heatmap.fitted(false));
    assert_eq!(min.as_deref(), Some("Min must be below Max, 50"));
    assert_eq!(max.as_deref(), Some("Max must be above Min, 60"));
}

#[test]
fn heatmaps_saved_with_a_fixed_or_no_range_load_to_the_same_scale() {
    // verifies REQ_META_HEATMAP, REQ_VIS_HEATMAP_PROPS, REQ_VIS_RANGE
    let fixed: Heatmap =
        serde_json::from_str(r#"{"traces": ["a"], "value_range": [1.0, 5.0]}"#).unwrap();
    assert_eq!(fixed.value_range, Ends::fixed((1.0, 5.0)));
    let fitted = Heatmap {
        expected: Some((0.0, 100.0)),
        fitted_range: Some((3.0, 7.0)),
        ..fixed
    };
    assert_eq!(fitted.shown_range(), (1.0, 5.0));
    // an automatic range took the expected one, else the values, as now
    for json in [r#"{"value_range": null}"#, r#"{"traces": ["a"]}"#] {
        let auto: Heatmap = serde_json::from_str(json).unwrap();
        assert_eq!(
            (auto.value_range, auto.fit),
            (Ends::default(), Fit::Expected)
        );
        let mut auto = Heatmap {
            expected: Some((0.0, 100.0)),
            fitted_range: Some((3.0, 7.0)),
            ..auto
        };
        assert_eq!(auto.shown_range(), (0.0, 100.0));
        auto.fit = Fit::Values;
        assert_eq!(auto.shown_range(), (3.0, 7.0));
        auto.fit = Fit::Expected;
        auto.expected = None;
        assert_eq!(auto.shown_range(), (3.0, 7.0));
        // the line at the cursor time as before: solid, every element marked
        assert_eq!(auto.points, ShowPoints::Always);
        assert_eq!(auto.line_width, 1.5);
        assert!(auto.line_styles.is_empty());
    }
    let set = Heatmap {
        value_range: Ends {
            min: None,
            max: Some(9.0),
        },
        fit: Fit::Values,
        points: ShowPoints::Never,
        line_width: 3.0,
        ..Heatmap::default()
    };
    let json = serde_json::to_string(&set).unwrap();
    let loaded: Heatmap = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_string(&loaded).unwrap(), json);
}

#[test]
fn a_grid_fills_its_frame_with_square_cells_only_while_they_fill_half_of_it() {
    // verifies REQ_VIS_HEATMAP_PROPS
    // 4 × 4 cells in a frame of 200 × 100: square cells of 25 fill half, so they stretch
    let [x, y] = grid_bounds(egui::vec2(200.0, 100.0), (4, 4));
    assert_eq!((x, y), ((-0.5, 3.5), (-3.5, 0.5)));
    // in a frame of 150 × 100 they fill two thirds: square, the columns centred
    let [x, y] = grid_bounds(egui::vec2(150.0, 100.0), (4, 4));
    assert_eq!(y, (-3.5, 0.5));
    assert!((x.1 - x.0 - 6.0).abs() < 1.0e-9, "{x:?}");
    assert!((x.0 + x.1 - 3.0).abs() < 1.0e-9, "{x:?}");
    // a small array in a tall card is stretched to fill it
    let [x, y] = grid_bounds(egui::vec2(80.0, 200.0), (8, 8));
    assert_eq!((x, y), ((-0.5, 7.5), (-7.5, 0.5)));
    // but its cells get no more than three times as high as wide: 10 × 30 in a card
    // of 80 × 640, which shows 21⅓ rows, centred
    let [x, y] = grid_bounds(egui::vec2(80.0, 640.0), (8, 8));
    assert_eq!(x, (-0.5, 7.5));
    assert!((y.1 - y.0 - 640.0 / 30.0).abs() < 1.0e-9, "{y:?}");
    assert!((y.0 + y.1 + 7.0).abs() < 1.0e-9, "{y:?}");
}

/// The y range the line at the cursor shows.
fn line_y(harness: &egui_kittest::Harness<'static, ViewState<Heatmap>>) -> (f64, f64) {
    let heatmap = &harness.state().view;
    (heatmap.y_view)
        .or_else(|| heatmap.value_range.over(heatmap.fitted(true)))
        .expect("a y range")
}

#[test]
fn the_y_axis_at_the_cursor_stays_where_zoomed_until_a_double_click() {
    // verifies REQ_VIS_HEATMAP_PROPS, REQ_VIS_PLOT_AXES
    let mut harness = heatmap_harness("frame", ArrayMode::AtCursor);
    harness.run();
    // the values 0 to 3 with a margin
    let (low, high) = line_y(&harness);
    assert!((low + 0.15).abs() < 1.0e-9 && (high - 3.15).abs() < 1.0e-9);
    assert!(harness.state().view.y_view.is_none());

    super::super::scroll_wheel(&mut harness, egui::pos2(200.0, 150.0), 100.0);
    let (low, high) = harness.state().view.y_view.expect("zoomed");
    assert!(high - low < 3.3 * 0.9, "{low} {high}");
    // it stays while the frame is shown again
    harness.run_steps(5);
    assert_eq!(harness.state().view.y_view, Some((low, high)));

    double_click(&mut harness, egui::pos2(200.0, 150.0));
    assert!(harness.state().view.y_view.is_none());
}

#[test]
fn a_heatmap_of_a_declared_trace_says_it_has_not_been_received() {
    // verifies REQ_SEL_DECLARED_PICK
    let mut model = crate::store::MemoryStore::default();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "frame".into(),
        unit: "V".into(),
        ..Default::default()
    });
    let heatmap = Heatmap {
        traces: ["frame".to_owned()].into(),
        ..Heatmap::default()
    };
    let harness = view_harness(heatmap, model, egui::vec2(400.0, 300.0), false);
    assert!(
        harness
            .query_by_label("frame has not been received")
            .is_some()
    );
}

/// The rect the grid of `harness` is painted in, and the frame of its plot.
fn grid_rect(
    harness: &egui_kittest::Harness<'static, ViewState<Heatmap>>,
) -> (egui::Rect, egui::Rect) {
    (harness.output().shapes.iter())
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                Some((mesh.calc_bounds(), clipped.clip_rect))
            }
            _ => None,
        })
        .expect("a grid")
}

/// The rect a grid of 3 × 3 cells fitted to the plot `frame` is painted in.
fn fitted_grid(frame: egui::Rect) -> egui::Rect {
    let [x, y] = grid_bounds(frame.size(), (3, 3));
    let cell = egui::vec2(
        frame.width() / (x.1 - x.0) as f32,
        frame.height() / (y.1 - y.0) as f32,
    );
    let min = frame.min + egui::vec2((-0.5 - x.0) as f32 * cell.x, (y.1 - 0.5) as f32 * cell.y);
    egui::Rect::from_min_size(min, 3.0 * cell)
}

/// The texts `harness` paints, each with its top left corner and colour, from the bottom
/// up.
fn painted_texts(
    harness: &egui_kittest::Harness<'static, ViewState<Heatmap>>,
) -> Vec<(String, egui::Pos2, Color32)> {
    let mut texts: Vec<(String, egui::Pos2, Color32)> = (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                Some((text.galley.text().to_owned(), text.pos, text.fallback_color))
            }
            _ => None,
        })
        .collect();
    texts.sort_by(|a, b| b.1.y.total_cmp(&a.1.y));
    texts
}

#[test]
fn the_colour_bar_is_labelled_with_the_lowest_middle_and_highest_value() {
    // verifies REQ_VIS_HEATMAP_SCALE
    // the scale fits the values 0 to 22 of the grid, or is set
    let rows = [
        (Ends::default(), ["0", "11", "22"]),
        (Ends::fixed((-10.0, 30.0)), ["-10", "10", "30"]),
    ];
    for (value_range, labels) in rows {
        let mut harness = heatmap_harness("grid", ArrayMode::OverTime);
        harness.state_mut().view.value_range = value_range;
        harness.run();
        let bar = painted_texts(&harness);
        let bar: Vec<&str> = (bar.iter())
            .filter(|(_, pos, _)| pos.x > 400.0 - COLOR_BAR_WIDTH)
            .map(|(text, ..)| text.as_str())
            .collect();
        assert_eq!(bar, labels);
    }
}

#[test]
fn the_wheel_zooms_a_grid_a_drag_pans_it_and_a_double_click_fits_it() {
    // verifies REQ_VIS_HEATMAP_PROPS, REQ_VIS_HEATMAP_ZOOM
    let mut harness = heatmap_harness("grid", ArrayMode::OverTime);
    harness.run();
    let (shown, frame) = grid_rect(&harness);
    // the grid fits the frame from the start, with square cells
    let fitted = fitted_grid(frame);
    assert!(
        (shown.min - fitted.min).length() < 0.5 && (shown.max - fitted.max).length() < 0.5,
        "{fitted:?} {shown:?}"
    );
    assert!((shown.width() - shown.height()).abs() < 0.5, "{shown:?}");
    let centre = shown.center();
    // without Ctrl
    super::super::scroll_wheel(&mut harness, centre, 100.0);
    let (zoomed, _) = grid_rect(&harness);
    let grown = zoomed.size() / shown.size();
    assert!(grown.x > 1.1 && grown.y > 1.1, "{shown:?} {zoomed:?}");

    drag(&mut harness, centre, centre + egui::vec2(30.0, 20.0));
    let (panned, _) = grid_rect(&harness);
    assert!(
        (panned.size() - zoomed.size()).length() < 0.5,
        "{zoomed:?} {panned:?}"
    );
    let moved = panned.center() - zoomed.center();
    assert!((moved - egui::vec2(30.0, 20.0)).length() < 1.0, "{moved:?}");

    double_click(&mut harness, centre);
    let (again, _) = grid_rect(&harness);
    assert!(
        (again.min - fitted.min).length() < 0.5,
        "{fitted:?} {again:?}"
    );
    assert!(
        (again.max - fitted.max).length() < 0.5,
        "{fitted:?} {again:?}"
    );
}
