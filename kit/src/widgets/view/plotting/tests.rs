use super::*;
use crate::widgets::testing::harness_builder;

#[test]
fn title_legend_entries_are_left_out_only_when_they_do_not_fit() {
    // verifies REQ_VIS_LEGEND
    // each entry 30 wide besides its name of 40, "…" 10
    let entries = [(30.0, 40.0), (30.0, 40.0), (30.0, 40.0)];
    assert_eq!(fit_title_legend(&entries, 210.0, 10.0), [40.0, 40.0, 40.0]);
    // the third one is cut off where its name keeps 16 or more, with room for no "…"
    assert_eq!(fit_title_legend(&entries, 200.0, 10.0), [40.0, 40.0, 30.0]);
    // else left out for "…"
    assert_eq!(fit_title_legend(&entries, 150.0, 10.0), [40.0, 40.0]);
    // the second one is cut off before the "…" of the third
    assert_eq!(fit_title_legend(&entries, 130.0, 10.0), [40.0, 20.0]);
    assert_eq!(fit_title_legend(&entries, 40.0, 10.0), Vec::<f32>::new());
}

#[test]
fn an_axis_fits_the_declared_ranges_grown_by_the_values() {
    // (values, declared range) of a trace: one declared with values beyond it, one not
    let a = (Some((10.0, 120.0)), Some((0.0, 100.0)));
    let b = (Some((-5.0, 5.0)), None);
    let c = (Some((-5.0, 7.0)), Some((0.0, 100.0)));
    // a single value, and one so large that the floats around it are 256 apart
    let one = (Some((5.0, 5.0)), None);
    let nanos = (Some((1.77e18, 1.77e18)), None);
    let cases = [
        // verifies REQ_META_FIT_PLOT
        (&[a, b][..], Fit::Expected, true, (-5.5, 120.0)),
        // verifies REQ_META_FIT_PLOT
        (&[a, b], Fit::Values, true, (-11.25, 126.25)),
        // verifies REQ_META_FIT_PLOT
        (&[a], Fit::Expected, true, (0.0, 120.0)),
        // verifies REQ_META_FIT_PLOT
        (&[a], Fit::Values, true, (4.5, 125.5)),
        // verifies REQ_META_FIT_PLOT
        (&[b], Fit::Expected, true, (-5.5, 5.5)),
        // verifies REQ_META_FIT_PLOT
        (&[b], Fit::Values, true, (-5.5, 5.5)),
        // verifies REQ_META_FIT_PLOT
        (&[one], Fit::Values, true, (4.5, 5.5)),
        // verifies REQ_META_FIT_PLOT
        (
            &[nanos],
            Fit::Values,
            true,
            (1.77e18 - 17_700.0, 1.77e18 + 17_700.0),
        ),
        // verifies REQ_META_HEATMAP
        (&[c], Fit::Expected, false, (-5.0, 100.0)),
        // verifies REQ_META_HEATMAP
        (&[c], Fit::Values, false, (-5.0, 7.0)),
    ];
    for (traces, fit, margin, expected) in cases {
        let fitted = fitted_range(fit, traces, margin);
        assert_eq!(fitted, Some(expected), "{traces:?} {fit:?} {margin}");
    }
}

#[test]
fn a_plot_has_no_frame_or_fill_of_its_own() {
    // verifies REQ_APP_SF_NO_LINES
    let mut harness = harness_builder(egui::vec2(800.0, 600.0)).build_ui_state(
        |ui, rect: &mut egui::Rect| {
            let plot = base_plot(egui::Id::unique("plot"), ui.visuals());
            *rect = plot.show(ui, |_| {}).response.rect;
        },
        egui::Rect::NOTHING,
    );
    harness.run();
    let rect = *harness.state();
    let shapes = &harness.output().shapes;
    let framed = crate::widgets::testing::painted_rects(shapes)
        .into_iter()
        .any(|shape| rect.contains_rect(shape.rect) && shape.fill.a() + shape.stroke.color.a() > 0);
    assert!(!framed);
}

#[test]
fn an_index_axis_labels_only_the_indices_of_the_array() {
    // verifies REQ_VIS_HEATMAP_MODE, REQ_VIS_XY_ARRAYS
    let label = |negate, len, value: f64| {
        let mark = egui_plot::GridMark {
            value,
            step_size: 1.0,
        };
        index_formatter(negate, len)(mark, &(-10.0..=10.0))
    };
    // (negate, value) -> label, on an axis of 8 indices
    let cases = [
        (false, 0.0, "0"),
        (false, 7.0, "7"),
        // not between the indices, and none before the first or past the last
        (false, 0.5, ""),
        (false, -1.0, ""),
        (false, 8.0, ""),
        // the rows of a grid run down, at -row
        (true, -7.0, "7"),
        (true, -8.0, ""),
        (true, 1.0, ""),
    ];
    for (negate, value, expected) in cases {
        assert_eq!(
            label(negate, 8, value),
            expected,
            "{value}, negated {negate}"
        );
    }
}

#[test]
fn an_integer_a_float_holds_rounded_is_not_written_as_if_exact() {
    // verifies REQ_VIS_TOOLTIP
    let written = |value: f64| {
        number_of(Some(NumberKind::Integer), value).format(Some(4), Default::default())
    };
    assert_eq!(written(-1_234_567.0), "-1234567");
    assert_eq!(written(1.7e18), "1.7e18");
}
