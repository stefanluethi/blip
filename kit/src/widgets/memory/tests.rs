use super::*;
use crate::store::MemoryStore;
use crate::store::testing::{receive, sample};
use crate::widgets::testing::{harness_builder, hover_tooltip};
use egui::epaint::RectShape;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

fn memory(used: u64, limit: u64, dropped_before: Option<u64>) -> Memory {
    Memory {
        used,
        limit,
        dropped_before,
    }
}

/// A harness showing the gauge of `memory` in a `width` wide ui, that holds the size
/// chosen.
fn harness(
    memory: Memory,
    kept: Option<(TimeBase, u64)>,
    sizes: &[u64],
    width: f32,
) -> Harness<'static, Option<u64>> {
    let sizes = sizes.to_vec();
    harness_builder(egui::vec2(width, 200.0)).build_ui_state(
        move |ui, chosen| {
            // at the right end, as in a bar, so that the popup fits to the left
            let layout = egui::Layout::right_to_left(egui::Align::Min);
            let size = ui
                .with_layout(layout, |ui| show(ui, memory, kept, &sizes))
                .inner;
            *chosen = size.or(*chosen);
        },
        None,
    )
}

fn rects(harness: &Harness<'_, Option<u64>>) -> Vec<RectShape> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

/// The bars painted, track first: the rects 4 high that are as wide as the track.
fn bars(harness: &Harness<'_, Option<u64>>) -> Vec<RectShape> {
    let all = rects(harness);
    (all.iter())
        .filter(|shape| shape.rect.height() == 4.0)
        .cloned()
        .collect()
}

fn open_popup(harness: &mut Harness<'_, Option<u64>>) {
    harness.get_by_label("Memory").click();
    harness.run();
    harness.run();
}

#[test]
fn the_amounts_are_in_the_unit_of_the_limit() {
    // verifies REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
    let cases = [
        (644_245_094, 2 * GIB, "0.6 / 2 GB", "0.6 GB of 2 GB in use"),
        (
            2_040_109_465,
            2 * GIB,
            "1.9 / 2 GB",
            "1.9 GB of 2 GB in use",
        ),
        (0, 2 * GIB, "0.0 / 2 GB", "0.0 GB of 2 GB in use"),
        (
            327_155_712,
            512 * MIB,
            "312 / 512 MB",
            "312 MB of 512 MB in use",
        ),
        (
            644_245_094,
            1_610_612_736,
            "0.6 / 1.5 GB",
            "0.6 GB of 1.5 GB in use",
        ),
    ];
    for (used, limit, chip, popup) in cases {
        let mut harness = harness(memory(used, limit, None), None, &[GIB], 400.0);
        harness.run();
        harness.get_by_label(chip);
        harness.get_by_label("Memory").click();
        harness.run();
        harness.get_by_label(popup);
    }
}

#[test]
fn a_drop_adds_the_time_kept_since() {
    // verifies REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
    let kept = Some((TimeBase::SinceBoot, 12_345_678_901));
    let plain = "1.0 / 2 GB of memory in use by the samples and logs.";
    let mut fills = vec![];
    for (dropped_before, label, hover) in [
        (None, None, plain.to_owned()),
        (
            Some(12_000_000_000),
            Some("Kept since 0:00:12"),
            format!("{plain} Data before 0:00:12.346 was dropped to stay within it."),
        ),
    ] {
        let kept = dropped_before.and(kept);
        let mut harness = harness(memory(GIB, 2 * GIB, dropped_before), kept, &[], 600.0);
        harness.run();
        assert_eq!(
            harness.query_by_label_contains("Kept since").is_some(),
            label.is_some()
        );
        if let Some(label) = label {
            harness.get_by_label(label);
        }
        let at = harness.get_by_label("Memory").rect().center();
        hover_tooltip(&mut harness, at);
        harness.get_by_label(&hover);
        let visuals = harness.ctx.global_style().visuals.clone();
        let bars: Vec<_> = bars(&harness).iter().map(|shape| shape.fill).collect();
        assert_eq!(
            bars,
            [visuals.tokens().hover, visuals.weak_text_color()],
            "{dropped_before:?}"
        );
        fills.push(bars);
    }
    assert_eq!(fills[0], fills[1]);
}

#[test]
fn the_gauge_shows_the_count_of_the_store() {
    // verifies REQ_MEM_GAUGE, REQ_MEM_GAUGE_DROPPED
    let mut store = MemoryStore::default();
    store.set_memory_limit(2 * GIB);
    for i in 0..1000 {
        receive(&mut store, "pc", &sample(i * 1_000_000, "a", i));
    }
    let (used, limit, unit) = amounts(store.memory_used(), 2 * GIB);
    let mut harness = harness_builder(egui::vec2(800.0, 600.0)).build_ui(move |ui| {
        gauge(ui, &store, &[]);
    });
    harness.run();
    harness.get_by_label(&format!("{used} / {limit} {unit}"));
}

#[test]
fn the_popup_chooses_a_size() {
    // verifies REQ_MEM_GAUGE_POPUP
    let kept = Some((TimeBase::SinceBoot, 12_345_678_901));
    let sizes = [GIB, 2 * GIB, 4 * GIB];
    for (dropped_before, hint) in [
        (
            None,
            "When it is full, the oldest data goes from the views; a saved recording keeps it.",
        ),
        (
            Some(12_000_000_000),
            "Data before 0:00:12.346 was dropped from the views; a saved recording keeps it.",
        ),
    ] {
        let kept = dropped_before.and(kept);
        let mut harness = harness(memory(GIB, 2 * GIB, dropped_before), kept, &sizes, 400.0);
        harness.run();
        open_popup(&mut harness);
        harness.get_by_label("1.0 GB of 2 GB in use");
        harness.get_by_value(hint);
        harness.get_by_label("Limit");
        let chip = harness.get_by_label("Memory").rect();
        let below = chip.right_bottom() + egui::vec2(-10.0, 20.0);
        let layer = harness.ctx.layer_id_at(below).expect("the popup");
        let popup = harness
            .ctx
            .memory(|memory| memory.area_rect(layer.id))
            .unwrap();
        assert!(
            (popup.width() - theme::POPUP_WIDTH).abs() < 1.0,
            "{popup:?}"
        );
        assert!(
            (popup.right() - chip.right()).abs() < 1.0,
            "{popup:?} {chip:?}"
        );
        assert!(popup.top() >= chip.bottom(), "{popup:?} {chip:?}");
        let tokens = harness.ctx.global_style().visuals.tokens();
        for (size, name) in sizes.iter().zip(["1 GB", "2 GB", "4 GB"]) {
            let at = harness.get_by_label(name).rect().center();
            let chosen = (rects(&harness).iter())
                .any(|shape| shape.fill == tokens.selected && shape.rect.contains(at));
            assert_eq!(chosen, *size == 2 * GIB, "{name}");
        }
    }
    let mut harness = harness(memory(GIB, 2 * GIB, None), None, &sizes, 400.0);
    harness.run();
    open_popup(&mut harness);
    harness.get_by_label("4 GB").click();
    harness.run();
    assert_eq!(*harness.state(), Some(4_294_967_296));
}

#[test]
fn a_bar_with_less_than_a_pixel_used_has_no_fill() {
    for used in [0, 10 * MIB] {
        let mut harness = harness(memory(used, 4 * GIB, None), None, &[], 400.0);
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        let fills: Vec<_> = bars(&harness).iter().map(|shape| shape.fill).collect();
        assert_eq!(fills, [tokens.hover], "{used}");
    }
}
