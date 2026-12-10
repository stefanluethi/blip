use super::*;
use std::cell::Cell;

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

/// What the widget `add` adds in `theme` paints while resting, hovered, pressed and
/// released, when a toggle is chosen and a combo box open: its rect and the rects painted.
fn by_state(
    theme: Theme,
    add: impl Fn(&mut egui::Ui) -> egui::Response,
) -> [(egui::Rect, Vec<egui::epaint::RectShape>); 4] {
    let ctx = themed(theme);
    let state = |events| {
        let (rect, shapes) = pass(&ctx, events, &add);
        (rect, painted_rects(&shapes).into_iter().cloned().collect())
    };
    state(vec![]);
    let resting = state(vec![]);
    let pos = resting.0.center();
    state(vec![egui::Event::PointerMoved(pos)]);
    let hovered = state(vec![]);
    state(vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }]);
    let pressed = state(vec![]);
    state(vec![egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    let released = state(vec![]);
    [resting, hovered, pressed, released]
}

/// The frame of a widget in a state of [`by_state`]: the rect painted on its rect.
fn frame((rect, shapes): &(egui::Rect, Vec<egui::epaint::RectShape>)) -> egui::epaint::RectShape {
    let frame = shapes.iter().find(|shape| shape.rect == *rect);
    frame.expect("framed").clone()
}

/// `layer`, e.g. a state fill, painted over `surface`, blended as egui does.
fn over(layer: Color32, surface: Color32) -> Color32 {
    surface.blend(layer)
}

/// The relative luminance of `color` of WCAG 2.2, from 0 to 1.
fn luminance(color: Color32) -> f32 {
    let rgba = egui::Rgba::from(color);
    0.2126 * rgba.r() + 0.7152 * rgba.g() + 0.0722 * rgba.b()
}

/// The contrast ratio of `a` and `b` of WCAG 2.2, from 1 to 21.
fn contrast(a: Color32, b: Color32) -> f32 {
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

/// A combo box, which the click of [`by_state`] opens.
fn combo(ui: &mut egui::Ui) -> egui::Response {
    let combo = egui::ComboBox::from_id_salt("combo").selected_text("Mean");
    combo.show_ui(ui, |ui| ui.label("Off")).response
}

#[test]
fn controls_keep_their_size_in_every_state() {
    // the toggles are chosen by the click that ends the states
    let (toggled, icon_toggled) = (Cell::new(false), Cell::new(false));
    let controls = [
        &(|ui: &mut egui::Ui| ui.button("Apply")) as &dyn Fn(&mut egui::Ui) -> _,
        &|ui: &mut egui::Ui| ui.add(icon_button("+")),
        &|ui: &mut egui::Ui| ui.add(selectable(false, "Choice")),
        &|ui: &mut egui::Ui| ui.add(selectable(true, "Choice")),
        &|ui: &mut egui::Ui| {
            let mut on = toggled.get();
            let response = ui.toggle_value(&mut on, "Follow");
            toggled.set(on);
            response
        },
        &|ui: &mut egui::Ui| {
            let response = ui.add(icon_button("+").selected(icon_toggled.get()));
            icon_toggled.set(icon_toggled.get() != response.clicked());
            response
        },
        &combo,
    ];
    for theme in [Theme::Light, Theme::Dark] {
        toggled.set(false);
        icon_toggled.set(false);
        for (index, add) in controls.into_iter().enumerate() {
            let states = by_state(theme, add);
            for (rect, shapes) in &states {
                assert_eq!(*rect, states[0].0, "{theme:?}, control {index}");
                // nor does what it paints on itself grow
                let grown = shapes.iter().find(|shape| {
                    shape.rect.contains(rect.center())
                        && shape.rect != *rect
                        && shape.rect.width() < 2.0 * rect.width()
                        && shape.stroke.width != FOCUS_WIDTH
                });
                assert!(grown.is_none(), "{theme:?}, control {index}: {grown:?}");
            }
        }
        assert!(toggled.get() && icon_toggled.get(), "{theme:?}");
    }
}

#[test]
fn hover_chosen_and_pressed_differ_in_both_themes() {
    for (theme, t) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        let none = Stroke::new(1.0, Color32::TRANSPARENT);
        let [resting, hovered, pressed, _] =
            by_state(theme, |ui| ui.add(icon_button("+"))).map(|state| frame(&state));
        assert_eq!((resting.fill, resting.stroke), (Color32::TRANSPARENT, none));
        // hover and pressed are fills without an edge
        assert_eq!((hovered.fill, hovered.stroke), (t.hover, none), "{theme:?}");
        assert_eq!(
            (pressed.fill, pressed.stroke),
            (t.pressed, none),
            "{theme:?}"
        );
        // what is chosen has the fill between them without an edge, toggled icons and
        // toggled buttons too, also under the pointer
        for add in [
            &(|ui: &mut egui::Ui| ui.add(selectable(true, "Choice")))
                as &dyn Fn(&mut egui::Ui) -> _,
            &|ui: &mut egui::Ui| ui.add(icon_button("+").selected(true)),
            &|ui: &mut egui::Ui| ui.add(egui::Button::new("Toggle").selected(true)),
        ] {
            let [chosen, chosen_hovered, ..] = by_state(theme, add).map(|state| frame(&state));
            assert_eq!(
                (chosen.fill, chosen.stroke),
                (t.selected, none),
                "{theme:?}"
            );
            assert_eq!(
                (chosen_hovered.fill, chosen_hovered.stroke),
                (t.selected, none),
                "{theme:?}"
            );
        }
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
}

#[test]
fn the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text() {
    let rgb = |color: Color32| u32::from_be_bytes([0, color.r(), color.g(), color.b()]);
    let light = [
        (LIGHT.band, 0xd4d8dd),
        (LIGHT.canvas, 0xe4e7ea),
        (LIGHT.panel, 0xf7f8f9),
        (LIGHT.card, 0xffffff),
        (LIGHT.text_weak, 0x484e55),
    ];
    let dark = [
        (DARK.band, 0x050608),
        (DARK.canvas, 0x16171c),
        (DARK.panel, 0x202328),
        (DARK.card, 0x25282e),
        (DARK.popup, 0x2c2f36),
        (DARK.border, 0x373a42),
        (DARK.border_strong, 0x444851),
        (DARK.text_weak, 0xb2b2c3),
    ];
    for (t, values) in [(&LIGHT, &light[..]), (&DARK, &dark[..])] {
        for &(token, value) in values {
            assert_eq!(rgb(token), value, "{token:?}");
        }
        let surfaces = [t.band, t.canvas, t.panel, t.card];
        let rising = |pair: &[Color32]| luminance(pair[0]) < luminance(pair[1]);
        assert!(surfaces.windows(2).all(rising), "{surfaces:?}");
        // where no line marks the edge between two areas, the step of their fills does
        for (a, b) in [
            (t.band, t.canvas),
            (t.band, t.panel),
            (t.panel, t.canvas),
            (t.card, t.canvas),
        ] {
            assert!(contrast(a, b) >= 1.12, "{a:?} {b:?}");
        }
        for surface in [t.band, t.canvas, t.panel, t.card, t.popup] {
            // WCAG 2.2 asks 4.5:1 for text, on the surface and on the state fills on it
            let [control, hover, selected, pressed] =
                [t.control, t.hover, t.selected, t.pressed].map(|fill| over(fill, surface));
            for next in [surface, control, hover, selected] {
                assert!(contrast(t.text, next) >= 4.5, "{next:?}");
                // on a chosen entry of the band or of a popup, `text` is drawn, not weak text
                if next == selected && (surface == t.band || surface == t.popup) {
                    continue;
                }
                assert!(contrast(t.text_weak, next) >= 4.5, "{next:?}");
            }
            // and 3:1 for the focus ring against what is next to it
            for next in [surface, hover, selected, pressed] {
                assert!(contrast(t.text, next) >= 3.0, "{next:?}");
            }
        }
    }
}

#[test]
fn the_fills_of_controls_are_layers_of_the_text_colour() {
    let light = [0.065, 0.12, 0.20, 0.28];
    let dark = [0.075, 0.13, 0.175, 0.235];
    for (t, opacities) in [(&LIGHT, light), (&DARK, dark)] {
        let fills = [t.control, t.hover, t.selected, t.pressed];
        for (fill, opacity) in fills.into_iter().zip(opacities) {
            let alpha = (opacity * 255.0_f32).round() as u8;
            let [r, g, b, _] = t.text.to_array();
            assert_eq!(fill, Color32::from_rgba_unmultiplied(r, g, b, alpha));
        }
        // each a step further from any surface it lies on, at rest too
        for surface in [t.band, t.canvas, t.panel, t.card, t.popup] {
            let steps = fills.map(|fill| contrast(over(fill, surface), surface));
            assert!(steps[0] > 1.0, "{surface:?}");
            assert!(
                steps.windows(2).all(|pair| pair[0] < pair[1]),
                "{surface:?}"
            );
        }
    }
}

#[test]
fn what_is_clicked_is_a_fill_and_what_is_typed_into_is_framed() {
    for (theme, t) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        // no edge at rest, under the pointer and pressed, but for the focus ring; released,
        // a number field takes typing in the frame of a field
        let clicked = [
            &(|ui: &mut egui::Ui| ui.button("Apply")) as &dyn Fn(&mut egui::Ui) -> _,
            &combo,
            &|ui: &mut egui::Ui| ui.add(egui::DragValue::new(&mut 1.5)),
            &|ui: &mut egui::Ui| {
                let options = [(0, "Off"), (1, "Mean"), (2, "Mean ±σ")];
                ui.horizontal(|ui| segmented(ui, &mut 1, &options)).response
            },
        ];
        for (index, add) in clicked.into_iter().enumerate() {
            for (rect, shapes) in by_state(theme, add).into_iter().take(3) {
                let edged = shapes.iter().find(|shape| {
                    shape.rect.contains(rect.center())
                        && !shape.stroke.is_empty()
                        && shape.stroke.width != FOCUS_WIDTH
                });
                assert!(edged.is_none(), "{theme:?}, control {index}: {edged:?}");
            }
        }
        // a disabled button differs from one at rest
        let [resting, ..] = by_state(theme, |ui| ui.button("Apply"));
        let [disabled, ..] = by_state(theme, |ui| {
            ui.add_enabled(false, egui::Button::new("Apply"))
        });
        assert_ne!(frame(&resting).fill, frame(&disabled).fill, "{theme:?}");
        // text fields keep their sunk fill in a frame, in every state
        let border = Stroke::new(1.0, t.border);
        for add in [
            &(|ui: &mut egui::Ui| ui.add(field(ui.visuals(), &mut String::new())))
                as &dyn Fn(&mut egui::Ui) -> _,
            &|ui: &mut egui::Ui| ui.add(wide_field(ui.visuals(), &mut "Search".to_owned())),
        ] {
            for state in by_state(theme, add) {
                let frame = frame(&state);
                assert_eq!((frame.fill, frame.stroke), (t.canvas, border), "{theme:?}");
            }
        }
    }
}

#[test]
fn checkboxes_are_filled_boxes_without_an_edge() {
    for theme in [Theme::Light, Theme::Dark] {
        // the box: the rect painted within the checkbox, smaller than it
        let boxed = |(rect, shapes): &(egui::Rect, Vec<egui::epaint::RectShape>)| {
            let inside = |shape: &&egui::epaint::RectShape| {
                rect.contains_rect(shape.rect) && shape.rect.height() < rect.height()
            };
            shapes.iter().find(inside).expect("a box").clone()
        };
        let [resting, hovered, ..] =
            by_state(theme, |ui| ui.checkbox(&mut false, "")).map(|state| boxed(&state));
        assert!(
            resting.fill.a() > 0 && resting.stroke.is_empty(),
            "{theme:?}"
        );
        assert!(hovered.fill.a() > resting.fill.a(), "{theme:?}");
        assert!(hovered.stroke.is_empty(), "{theme:?}");
        // a checked one has its tick on that box
        let ctx = themed(theme);
        let add = |ui: &mut egui::Ui| ui.checkbox(&mut true, "");
        pass(&ctx, vec![], &add);
        let (rect, shapes) = pass(&ctx, vec![], &add);
        let painted = painted_rects(&shapes).into_iter().cloned().collect();
        let checked = boxed(&(rect, painted));
        assert_eq!(checked.fill, resting.fill, "{theme:?}");
        let tick = shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Path(path) => path.points.iter().all(|&p| checked.rect.contains(p)),
            _ => false,
        });
        assert!(tick, "{theme:?}");
    }
}

#[test]
fn the_chrome_is_grey_and_takes_no_accent() {
    // the colour of a translucent fill, not its blend with black
    let grey = |color: Color32| {
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        r.max(g).max(b) - r.min(g).min(b) <= 0x18
    };
    for (theme, t) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        // every colour of the installed visuals, as their debug text writes it
        // (`#RR_GG_BB_AA`, premultiplied), but the status colours
        let visuals = format!("{:?}", themed(theme).style_of(theme).visuals);
        let installed: Vec<Color32> = (visuals.split('#').skip(1))
            .map(|hex| {
                let byte = |i: usize| u8::from_str_radix(&hex[3 * i..3 * i + 2], 16).expect("hex");
                Color32::from_rgba_premultiplied(byte(0), byte(1), byte(2), byte(3))
            })
            .filter(|color| ![t.warn, t.error].contains(color))
            .collect();
        assert!(installed.len() > 30, "{visuals}");
        let tokens = [
            t.band,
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
        for color in installed.into_iter().chain(tokens) {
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
