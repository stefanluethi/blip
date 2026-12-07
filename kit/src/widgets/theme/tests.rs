use super::*;

#[test]
fn the_first_traces_take_the_palette_and_later_ones_still_differ() {
    let visuals = Visuals::dark();
    assert_eq!(trace_color(&visuals, 0), DARK.traces[0]);
    let colors: std::collections::BTreeSet<[u8; 4]> = (0..12)
        .map(|i| trace_color(&visuals, i).to_array())
        .collect();
    assert_eq!(colors.len(), 12);
}

#[test]
fn the_palette_wraps_without_the_grey() {
    let visuals = Visuals::light();
    assert_eq!(palette_color(&visuals, 5), LIGHT.traces[0]);
    assert!((0..5).all(|i| palette_color(&visuals, i) != palette_grey(&visuals)));
}

/// The rects painted in `shapes`, e.g. the frames of buttons and the marks of states.
pub(crate) fn painted_rects(
    shapes: &[egui::epaint::ClippedShape],
) -> Vec<&egui::epaint::RectShape> {
    (shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .collect()
}

/// A context with the theme installed, in `theme`.
fn themed(theme: Theme) -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx);
    ctx.set_theme(theme);
    ctx
}

/// Runs a pass of `ctx` with `events`: the rect of the widget `add` adds and the shapes.
fn pass(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    add: &impl Fn(&mut egui::Ui) -> egui::Response,
) -> (egui::Rect, Vec<egui::epaint::ClippedShape>) {
    let input = egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(400.0, 300.0),
        )),
        ..Default::default()
    };
    let mut rect = egui::Rect::NOTHING;
    let mut output = ctx.run_ui(input, |ui| rect = add(ui).rect);
    output.textures_delta.clear();
    (rect, output.shapes)
}

/// The rect and the frame of the widget `add` adds in `theme` while resting, hovered and
/// pressed.
fn by_state(
    theme: Theme,
    add: impl Fn(&mut egui::Ui) -> egui::Response,
) -> [(egui::Rect, egui::epaint::RectShape); 3] {
    let ctx = themed(theme);
    let frame = |events| {
        let (rect, shapes) = pass(&ctx, events, &add);
        let frame = painted_rects(&shapes)
            .into_iter()
            .find(|shape| shape.rect == rect);
        (rect, frame.expect("framed").clone())
    };
    frame(vec![]);
    let resting = frame(vec![]);
    let pos = resting.0.center();
    frame(vec![egui::Event::PointerMoved(pos)]);
    let hovered = frame(vec![]);
    frame(vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }]);
    let pressed = frame(vec![]);
    [resting, hovered, pressed]
}

/// The contrast ratio of `a` and `b` of WCAG 2.2, from 1 to 21.
fn contrast(a: Color32, b: Color32) -> f32 {
    let luminance = |color: Color32| {
        let rgba = egui::Rgba::from(color);
        0.2126 * rgba.r() + 0.7152 * rgba.g() + 0.0722 * rgba.b()
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn choices_share_their_row_equally_unless_a_long_one_needs_more() {
    // all fit equally
    assert_eq!(share_widths(&[30.0, 40.0, 45.0], 150.0), [50.0; 3]);
    // the long one gets its width, the others share the rest equally
    assert_eq!(share_widths(&[30.0, 40.0, 70.0], 150.0), [40.0, 40.0, 70.0]);
    // and a short one that then needs more too
    assert_eq!(share_widths(&[30.0, 42.0, 70.0], 150.0), [38.0, 42.0, 70.0]);
    // in a panel too narrow for them, all are equal and cut off
    assert_eq!(share_widths(&[30.0, 40.0, 70.0], 120.0), [40.0; 3]);

    // measured in a ui
    let ctx = egui::Context::default();
    install(&ctx);
    let mut widths = vec![];
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(400.0, 300.0),
        )),
        ..Default::default()
    };
    let _ = ctx.run_ui(input, |ui| {
        for room in [180.0, 60.0] {
            ui.allocate_ui(egui::vec2(room, 24.0), |ui| {
                let long = [(0, "Off"), (1, "Mean"), (2, "Mean ±σ")];
                widths.push(segment_widths(ui, &long));
            });
        }
    });
    let [wide, narrow] = [&widths[0], &widths[1]];
    assert!(wide[2] > wide[1] && wide[1] == wide[0], "{wide:?}");
    assert!(
        (wide.iter().sum::<f32>() - (180.0 - 4.0)).abs() < 0.5,
        "{wide:?}"
    );
    assert!(narrow.iter().all(|&width| width == narrow[0]), "{narrow:?}");
    assert!(
        (narrow.iter().sum::<f32>() - (60.0 - 4.0)).abs() < 0.5,
        "{narrow:?}"
    );
}

#[test]
fn buttons_framed_only_while_hovered_keep_their_size() {
    for add in [
        &(|ui: &mut egui::Ui| ui.add(icon_button("+"))) as &dyn Fn(&mut egui::Ui) -> _,
        &|ui: &mut egui::Ui| ui.add(selectable(false, "Choice")),
        &|ui: &mut egui::Ui| ui.add(selectable(true, "Choice")),
    ] {
        let [resting, hovered, pressed] = by_state(Theme::Light, add).map(|(rect, _)| rect);
        assert_eq!(resting, hovered);
        assert_eq!(resting, pressed);
    }
}

#[test]
fn hover_chosen_and_pressed_differ_in_both_themes() {
    for (theme, t) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        let none = Stroke::new(1.0, Color32::TRANSPARENT);
        let [resting, hovered, pressed] =
            by_state(theme, |ui| ui.add(icon_button("+"))).map(|(_, frame)| frame);
        assert_eq!((resting.fill, resting.stroke), (Color32::TRANSPARENT, none));
        // hover and pressed are fills without an edge
        assert_eq!((hovered.fill, hovered.stroke), (t.hover, none), "{theme:?}");
        assert_eq!(
            (pressed.fill, pressed.stroke),
            (t.pressed, none),
            "{theme:?}"
        );
        // what is chosen has the fill between them and the faint edge, toggled icons too,
        // the edge stronger under the pointer
        let chosen_edge = Stroke::new(1.0, t.text_faint);
        for add in [
            &(|ui: &mut egui::Ui| ui.add(selectable(true, "Choice")))
                as &dyn Fn(&mut egui::Ui) -> _,
            &|ui: &mut egui::Ui| ui.add(icon_button("+").selected(true)),
        ] {
            let [chosen, chosen_hovered, _] = by_state(theme, add).map(|(_, frame)| frame);
            assert_eq!((chosen.fill, chosen.stroke), (t.selected, chosen_edge));
            assert_eq!(chosen_hovered.stroke, Stroke::new(1.0, t.text_weak));
        }
        // each a step further from the card
        let [hover, selected, pressed] =
            [t.hover, t.selected, t.pressed].map(|fill| contrast(fill, t.card));
        assert!(
            1.0 < hover && hover < selected && selected < pressed,
            "{theme:?}"
        );
    }
}

#[test]
fn the_keyboard_focus_is_a_ring_of_the_text_colour_that_stands_out() {
    let ctx = themed(Theme::Dark);
    let add = |ui: &mut egui::Ui| ui.add(egui::Button::new("Focus"));
    let tab = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let (rect, shapes) = pass(&ctx, vec![], &add);
    assert!(
        !painted_rects(&shapes)
            .iter()
            .any(|shape| shape.stroke.width == 2.0)
    );
    let (_, shapes) = pass(&ctx, vec![tab], &add);
    let ring = painted_rects(&shapes)
        .into_iter()
        .find(|shape| shape.stroke == Stroke::new(2.0, DARK.text))
        .expect("a ring");
    assert_eq!(ring.rect, rect.expand(1.0));
    assert_eq!(ring.stroke_kind, egui::StrokeKind::Outside);

    // WCAG 2.2 asks 3:1 against what is next to it
    for t in [&LIGHT, &DARK] {
        for next in [t.canvas, t.panel, t.card, t.hover, t.selected, t.pressed] {
            assert!(contrast(t.text, next) >= 3.0, "{next:?}");
        }
    }
}

#[test]
fn the_chrome_is_grey_and_takes_no_accent() {
    let grey = |color: Color32| {
        let [r, g, b, _] = color.to_array();
        r.max(g).max(b) - r.min(g).min(b) <= 0x18
    };
    for (t, base) in [(&LIGHT, Visuals::light()), (&DARK, Visuals::dark())] {
        let v = visuals(t, base);
        let w = &v.widgets;
        let chrome = [
            v.selection.bg_fill,
            v.selection.stroke.color,
            v.hyperlink_color,
            v.text_cursor.stroke.color,
            v.ime_composition.active_underline_stroke.color,
            v.ime_composition.inactive_underline_stroke.color,
            w.active.bg_fill,
            w.active.weak_bg_fill,
            w.active.bg_stroke.color,
            w.hovered.bg_stroke.color,
            t.canvas,
            t.panel,
            t.card,
            t.control,
            t.hover,
            t.selected,
            t.pressed,
            t.popup,
            t.border,
            t.border_strong,
            t.text,
            t.text_weak,
            t.text_faint,
        ];
        for color in chrome {
            assert!(grey(color), "{color:?}");
            assert!(![t.accent, t.accent_text].contains(&color), "{color:?}");
        }
    }
    // the accent is for applications: blip-kit draws with the colours above
    let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("sources") {
            let path = entry.expect("entry").path();
            let name = path.file_name().and_then(|name| name.to_str());
            if path.is_dir() {
                dirs.push(path);
            } else if !matches!(name, Some("theme.rs" | "tests.rs")) {
                let source = std::fs::read_to_string(&path).expect("source");
                assert!(!source.contains("accent"), "{}", path.display());
            }
        }
    }
}
