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

/// A context with the theme installed, in `theme`.
fn themed(theme: Theme) -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx);
    ctx.set_theme(theme);
    ctx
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

#[test]
fn the_surfaces_step_up_from_the_band_and_carry_the_edges_and_text() {
    // verifies REQ_APP_HL_FOCUS, REQ_APP_SF_EDGES, REQ_APP_SF_SCALE, REQ_APP_SF_TEXT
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
    // verifies REQ_APP_HL_CHOSEN, REQ_APP_HL_STATES, REQ_APP_SF_LAYERS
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
fn the_chrome_is_grey_and_takes_no_accent() {
    // verifies REQ_APP_HL_NO_HUE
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
