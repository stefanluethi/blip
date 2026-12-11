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
