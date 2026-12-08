//! The look of blip: the light and dark "Control Room" themes, with the areas told apart
//! by their fills and the views as cards on a darker canvas, the IBM colour-blind-safe palette for the traces, and Fira Sans
//! and Fira Code for the text, as in the documentation.

use crate::store::logs::LogLevel;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke};
use egui::{FontId, TextStyle, Theme, Visuals};
use std::collections::BTreeMap;

/// The corner radius of the cards of the views.
pub const CARD_RADIUS: u8 = 4;
/// The corner radius of buttons, fields and other controls.
pub const CONTROL_RADIUS: u8 = 3;
/// The corner radius of menus, popups and tooltips.
const POPUP_RADIUS: u8 = 4;
/// The height of buttons, fields, checkboxes and the rows of trees, so that they line up.
pub const CONTROL_HEIGHT: f32 = 24.0;
/// The margin of text fields, which makes them as high as the other controls with the
/// body text: the text, these margins and the stroke.
pub const FIELD_MARGIN: egui::Margin = egui::Margin::symmetric(GAP_MEDIUM as i8, 3);

// The steps of the spacing. Views and panels take their gaps, margins and paddings
// from these, not from numbers of their own.
/// The smallest gap, e.g. between the rows of a tooltip or inside a small button.
pub const GAP_TIGHT: f32 = 2.0;
/// The gap between rows and parts that belong together.
pub const GAP_SMALL: f32 = 4.0;
/// The gap between groups in a row, and the room at the sides of the text of fields,
/// chips and menus.
pub const GAP_MEDIUM: f32 = 6.0;
/// The gap between the cards of the views and around them, and between controls.
pub const GAP: f32 = 8.0;
/// The room between the edge of a card or a panel and its content.
pub const PADDING: f32 = 10.0;
/// The gap between the columns of a grid of values.
pub const COLUMN_GAP: f32 = 12.0;
/// The height of the tab bars, the title bars of the cards and the controls of the
/// bottom bar.
pub const BAR_HEIGHT: f32 = 28.0;
/// The width of dialogs and toasts.
pub const DIALOG_WIDTH: f32 = 320.0;
/// The padding of a group of tabs between the edge of its card and its content, below the
/// tab row at the top. A view or tab dragged onto it goes beside the whole group.
#[cfg(feature = "workbench")]
pub(crate) const DROP_BAND: f32 = 12.0;

/// The colours of a theme.
pub struct Tokens {
    /// The menu band at the top, the lowest surface, below the canvas.
    pub band: Color32,
    /// Behind the cards of the views.
    pub canvas: Color32,
    /// The side panes and the bottom bar, between the canvas and the cards.
    panel: Color32,
    /// The cards of the views, also behind the plots.
    pub card: Color32,
    /// Buttons and other controls at rest. This and the three states after it are the
    /// text colour at a low opacity, layers to paint over a surface, so that a control
    /// shows the same step above the band, the canvas, a panel, a card or a popup.
    pub control: Color32,
    /// A control under the pointer, a layer a step stronger than `control`.
    pub hover: Color32,
    /// What is chosen, a layer a step stronger than `hover`: a toggled button, a chosen
    /// row, the open tab and the title bar of the selected view.
    pub selected: Color32,
    /// A control while it is pressed, a layer a step stronger than `selected`.
    pub pressed: Color32,
    /// Menus, popups and tooltips.
    popup: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    text: Color32,
    /// Secondary text, like labels and hints.
    text_weak: Color32,
    /// Text that stays in the background, like the times of log entries.
    pub text_faint: Color32,
    /// A blue for an application to mark its own UI with. The widgets and the workbench
    /// use none: their chrome is grey, the traces and the status colours carry the colour.
    pub accent: Color32,
    /// Text on the accent.
    pub on_accent: Color32,
    /// The time cursor, apart from the trace colours, most of which are saturated.
    cursor: Color32,
    /// Marks drawn on the colours of the traces, e.g. the check of a checked trace.
    on_trace: Color32,
    /// The accent as text and lines on the canvas, panels and cards.
    pub accent_text: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub error: Color32,
    pub debug: Color32,
    pub trace: Color32,
    /// The colours of the traces, in order: the IBM colour-blind-safe palette ordered
    /// so that neighbours differ most, and a grey as the sixth.
    traces: [Color32; 6],
    /// How much of a colour tints the card, e.g. for the bands of states, little so
    /// that the bands stay quiet under their edges in the full colour.
    pub tint: f32,
}

/// `color` at `opacity`, a layer that lies the same step above any surface it is painted on.
const fn layer(color: Color32, opacity: f32) -> Color32 {
    let alpha = (opacity * 255.0 + 0.5) as u8;
    Color32::from_rgba_unmultiplied_const(color.r(), color.g(), color.b(), alpha)
}

const LIGHT_TEXT: Color32 = Color32::from_rgb(0x24, 0x29, 0x2e);
const DARK_TEXT: Color32 = Color32::from_rgb(0xcc, 0xcc, 0xdc);

pub const LIGHT: Tokens = Tokens {
    band: Color32::from_rgb(0xd4, 0xd8, 0xdd),
    canvas: Color32::from_rgb(0xe4, 0xe7, 0xea),
    panel: Color32::from_rgb(0xf7, 0xf8, 0xf9),
    card: Color32::from_rgb(0xff, 0xff, 0xff),
    control: layer(LIGHT_TEXT, 0.065),
    hover: layer(LIGHT_TEXT, 0.12),
    selected: layer(LIGHT_TEXT, 0.20),
    pressed: layer(LIGHT_TEXT, 0.28),
    popup: Color32::from_rgb(0xff, 0xff, 0xff),
    border: Color32::from_rgb(0xdc, 0xde, 0xe1),
    border_strong: Color32::from_rgb(0xc7, 0xca, 0xcf),
    text: LIGHT_TEXT,
    text_weak: Color32::from_rgb(0x48, 0x4e, 0x55),
    text_faint: Color32::from_rgb(0x87, 0x8d, 0x95),
    accent: Color32::from_rgb(0x38, 0x71, 0xdc),
    cursor: Color32::from_rgb(0x3a, 0x3f, 0x46),
    on_trace: Color32::from_rgb(0x12, 0x13, 0x18),
    on_accent: Color32::WHITE,
    accent_text: Color32::from_rgb(0x1f, 0x62, 0xe0),
    ok: Color32::from_rgb(0x1f, 0x9d, 0x55),
    warn: Color32::from_rgb(0xb1, 0x71, 0x0d),
    error: Color32::from_rgb(0xd9, 0x3a, 0x3a),
    debug: Color32::from_rgb(0x7b, 0x61, 0xd9),
    trace: Color32::from_rgb(0x8e, 0x91, 0x99),
    traces: [
        Color32::from_rgb(0x64, 0x8f, 0xff),
        Color32::from_rgb(0xfe, 0x61, 0x00),
        Color32::from_rgb(0xdc, 0x26, 0x7f),
        Color32::from_rgb(0xff, 0xb0, 0x00),
        Color32::from_rgb(0x78, 0x5e, 0xf0),
        Color32::from_rgb(0x6b, 0x72, 0x80),
    ],
    tint: 0.14,
};

pub const DARK: Tokens = Tokens {
    band: Color32::from_rgb(0x05, 0x06, 0x08),
    canvas: Color32::from_rgb(0x16, 0x17, 0x1c),
    panel: Color32::from_rgb(0x20, 0x23, 0x28),
    card: Color32::from_rgb(0x25, 0x28, 0x2e),
    control: layer(DARK_TEXT, 0.075),
    hover: layer(DARK_TEXT, 0.13),
    selected: layer(DARK_TEXT, 0.175),
    pressed: layer(DARK_TEXT, 0.235),
    popup: Color32::from_rgb(0x2c, 0x2f, 0x36),
    border: Color32::from_rgb(0x37, 0x3a, 0x42),
    border_strong: Color32::from_rgb(0x44, 0x48, 0x51),
    text: DARK_TEXT,
    text_weak: Color32::from_rgb(0xb2, 0xb2, 0xc3),
    text_faint: Color32::from_rgb(0x6e, 0x6e, 0x80),
    accent: Color32::from_rgb(0x3d, 0x71, 0xd9),
    cursor: Color32::from_rgb(0xec, 0xec, 0xf4),
    on_trace: Color32::from_rgb(0x12, 0x13, 0x18),
    on_accent: Color32::WHITE,
    accent_text: Color32::from_rgb(0x6e, 0x9f, 0xff),
    ok: Color32::from_rgb(0x3f, 0xbf, 0x72),
    warn: Color32::from_rgb(0xe3, 0xa9, 0x3a),
    error: Color32::from_rgb(0xf2, 0x61, 0x5b),
    debug: Color32::from_rgb(0xa6, 0x8b, 0xfa),
    trace: Color32::from_rgb(0x80, 0x83, 0x8b),
    traces: [
        Color32::from_rgb(0x64, 0x8f, 0xff),
        Color32::from_rgb(0xfe, 0x61, 0x00),
        Color32::from_rgb(0xdc, 0x26, 0x7f),
        Color32::from_rgb(0xff, 0xb0, 0x00),
        Color32::from_rgb(0x78, 0x5e, 0xf0),
        Color32::from_rgb(0x9a, 0xa0, 0xa6),
    ],
    tint: 0.16,
};

/// The colours of the theme of `visuals`.
pub fn tokens(visuals: &Visuals) -> &'static Tokens {
    if visuals.dark_mode { &DARK } else { &LIGHT }
}

/// [`tokens`] as a method of what carries the visuals.
pub trait TokensExt {
    fn tokens(&self) -> &'static Tokens;
}

impl TokensExt for egui::Ui {
    fn tokens(&self) -> &'static Tokens {
        tokens(self.visuals())
    }
}

impl TokensExt for Visuals {
    fn tokens(&self) -> &'static Tokens {
        tokens(self)
    }
}

/// A single-line text field with the margins of the controls, in the theme of `visuals`.
/// It keeps a frame, unlike the controls that are clicked; the frame holds the margins,
/// so [`egui::TextEdit::margin`] has no effect on it.
pub fn field<'t>(visuals: &Visuals, text: &'t mut dyn egui::TextBuffer) -> egui::TextEdit<'t> {
    egui::TextEdit::singleline(text).frame(field_frame(visuals, FIELD_MARGIN))
}

/// A text field that takes the whole width.
pub fn wide_field<'t>(visuals: &Visuals, text: &'t mut dyn egui::TextBuffer) -> egui::TextEdit<'t> {
    field(visuals, text).desired_width(f32::INFINITY)
}

/// The frame of a text field with `margin` around its text: the sunk canvas in a
/// `border` edge. egui would draw it with the stroke of the buttons, which is invisible.
pub(crate) fn field_frame(visuals: &Visuals, margin: egui::Margin) -> egui::Frame {
    let t = tokens(visuals);
    egui::Frame::new()
        .fill(t.canvas)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CONTROL_RADIUS)
        // the stroke takes a point of the margin, as egui's own frame does
        .inner_margin(margin - 1)
}

/// Adds `field`, named `name` for screen readers as no label shows beside it, and keeps
/// the focus on it. Gives `None` while editing, then whether it ended without Escape.
pub fn focused_edit(ui: &mut egui::Ui, field: egui::TextEdit<'_>, name: &str) -> Option<bool> {
    let response = ui.add(field).accessible_name(name);
    if response.lost_focus() {
        return Some(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
    }
    response.request_focus();
    None
}

/// The widest an empty-state hint gets before it wraps.
const HINT_WIDTH: f32 = 320.0;

/// Puts `text` centred in `area` with centred lines that wrap at [`HINT_WIDTH`] or the
/// area width, on a card patch if `patch`.
fn put_hint(ui: &mut egui::Ui, area: egui::Rect, text: &str, patch: bool) {
    let width = (area.width() - 2.0 * GAP).clamp(0.0, HINT_WIDTH);
    let font = TextStyle::Body.resolve(ui.style());
    let size = (ui.painter())
        .layout(text.to_owned(), font, Color32::PLACEHOLDER, width)
        .size();
    let rect = egui::Rect::from_center_size(area.center(), size);
    if patch {
        let patch = rect.expand2(egui::vec2(GAP, GAP_SMALL)).intersect(area);
        ui.painter()
            .rect_filled(patch, CONTROL_RADIUS, ui.tokens().card);
    }
    // not selectable, so clicks and drags on it reach the plot below
    let label = egui::Label::new(egui::RichText::new(text).color(ui.tokens().text_weak))
        .wrap_mode(egui::TextWrapMode::Wrap)
        .selectable(false);
    let layout = egui::Layout::top_down(egui::Align::Center);
    let builder = egui::UiBuilder::new().max_rect(rect).layout(layout);
    ui.scope_builder(builder, |ui| ui.put(rect, label));
}

/// The hint of a view with nothing to show: one short sentence centred in the area left
/// in `ui`.
pub fn hint(ui: &mut egui::Ui, text: &str) {
    let area = ui.available_rect_before_wrap();
    ui.scope(|ui| {
        ui.set_clip_rect(area.intersect(ui.clip_rect()));
        put_hint(ui, area, text, false);
    });
}

/// The hint of a view that still draws its `frame`, centred on the frame on a card patch
/// so that the grid does not cross it.
pub fn hint_over(ui: &mut egui::Ui, frame: egui::Rect, text: &str) {
    ui.scope(|ui| {
        ui.set_clip_rect(frame.intersect(ui.clip_rect()));
        put_hint(ui, frame, text, true);
    });
}

/// The hint of a panel or a popup with nothing to show: at the top left, wrapped to the
/// width of the panel.
pub fn panel_hint(ui: &mut egui::Ui, text: &str) {
    let text = egui::RichText::new(text).color(ui.tokens().text_weak);
    ui.add(egui::Label::new(text).wrap());
}

/// The width of a popup that opens from a chip, e.g. the list of connections.
pub const POPUP_WIDTH: f32 = 300.0;

/// A chip of a bar: a button without an edge in the `control` fill, `hover` under the
/// pointer and `selected` while what it opens is open. Returns its click response.
pub fn chip(
    ui: &mut egui::Ui,
    id: egui::Id,
    selected: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let t = ui.tokens();
    // the frame shows the state of the previous frame, as it is drawn before the click
    // is sensed on it
    let hovered = (ui.ctx().read_response(id)).is_some_and(|chip| chip.hovered());
    let fill = if selected {
        t.selected
    } else if hovered {
        t.hover
    } else {
        t.control
    };
    // a point more margin than a field, as the chip has no stroke, so that it is as high
    let margin = egui::Margin::symmetric(GAP as i8, FIELD_MARGIN.top) + 1;
    let frame = egui::Frame::NONE
        .fill(fill)
        .corner_radius(CONTROL_RADIUS)
        .inner_margin(margin);
    let rect = frame
        .show(ui, |ui| {
            // a row of the chip is as high as its margins leave of a control
            ui.spacing_mut().interact_size.y = CONTROL_HEIGHT - margin.sum().y;
            add_contents(ui);
        })
        .response
        .rect;
    ui.interact(rect, id, egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Installs the fonts, their sizes and the light and the dark theme.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.on_end_pass("focus ring", std::sync::Arc::new(paint_focus_ring));
    ctx.set_visuals_of(Theme::Light, visuals(&LIGHT, Visuals::light()));
    ctx.set_visuals_of(Theme::Dark, visuals(&DARK, Visuals::dark()));
    let text_styles: BTreeMap<TextStyle, FontId> = [
        (TextStyle::Heading, FontId::proportional(20.0)),
        (TextStyle::Body, FontId::proportional(13.0)),
        (TextStyle::Monospace, FontId::monospace(12.0)),
        (TextStyle::Button, FontId::proportional(13.0)),
        (TextStyle::Small, FontId::proportional(11.0)),
    ]
    .into();
    ctx.all_styles_mut(move |style| {
        style.text_styles = text_styles.clone();
        let spacing = &mut style.spacing;
        spacing.interact_size.y = CONTROL_HEIGHT;
        spacing.button_padding = egui::vec2(GAP, GAP_TIGHT);
        spacing.item_spacing = egui::vec2(GAP, 3.0);
        spacing.indent = 2.0 * GAP;
        spacing.menu_margin = egui::Margin::same(GAP_MEDIUM as i8);
    });
}

/// Fira Sans Book for text, with digits of equal width so that changing values keep their
/// place, and Fira Code for values, both subset (see `assets/fonts`), then the Phosphor icons and egui's default fonts for the glyphs they lack.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        let data = FontData::from_static(bytes);
        fonts.font_data.insert(name.to_owned(), data.into());
    };
    add(
        "Fira Sans",
        include_bytes!("../../assets/fonts/FiraSans-Book.ttf"),
    );
    add(
        "Fira Code",
        include_bytes!("../../assets/fonts/FiraCode-Regular.ttf"),
    );
    add("phosphor", egui_phosphor::Variant::Regular.font_bytes());
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "Fira Sans".to_owned());
    proportional.insert(1, "phosphor".to_owned());
    let monospace = fonts.families.entry(FontFamily::Monospace).or_default();
    monospace.insert(0, "Fira Code".to_owned());
    monospace.push("phosphor".to_owned());
    fonts
}

/// `base` in the colours of `t`.
fn visuals(t: &Tokens, base: Visuals) -> Visuals {
    let dark = base.dark_mode;
    let mut v = base;
    v.panel_fill = t.panel;
    // egui fills its wells with it, e.g. behind scroll bars, as the cards
    v.extreme_bg_color = t.card;
    v.text_edit_bg_color = Some(t.canvas);
    v.faint_bg_color = t.control;
    v.code.bg_color = t.control;
    v.window_fill = t.popup;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_corner_radius = CornerRadius::same(POPUP_RADIUS);
    v.menu_corner_radius = CornerRadius::same(POPUP_RADIUS);
    let shadow_alpha = if dark { 120 } else { 28 };
    v.window_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    v.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    // grey, as the rest of the chrome: colour in a view means data
    v.selection.bg_fill = t.selected;
    v.selection.stroke = Stroke::new(1.0, t.text);
    v.hyperlink_color = t.text;
    v.text_cursor.stroke.color = t.text;
    v.ime_composition.active_underline_stroke.color = t.text;
    v.ime_composition.inactive_underline_stroke.color = t.text;
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.error;
    v.weak_text_color = Some(t.text_weak);
    // the indentation alone shows the levels of trees
    v.indent_has_left_vline = false;

    let radius = CornerRadius::same(CONTROL_RADIUS);
    // what is clicked is a fill without a frame: egui shares this stroke between
    // buttons, combo boxes, number and text fields and checkboxes, so it is invisible
    // but keeps its width, so that nothing moves, and `field` frames the text fields
    let no_edge = Stroke::new(1.0, Color32::TRANSPARENT);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.panel;
    w.noninteractive.weak_bg_fill = t.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
    w.noninteractive.corner_radius = radius;
    // `bg_fill` is the box of a checkbox or a radio button, which has no edge either
    w.inactive.bg_fill = layer(t.text, 0.18);
    w.inactive.weak_bg_fill = t.control;
    w.inactive.bg_stroke = no_edge;
    w.inactive.fg_stroke = Stroke::new(1.0, t.text);
    w.inactive.corner_radius = radius;
    w.hovered.bg_fill = layer(t.text, 0.26);
    w.hovered.weak_bg_fill = t.hover;
    w.hovered.bg_stroke = no_edge;
    w.hovered.fg_stroke = Stroke::new(1.5, t.text);
    w.hovered.corner_radius = radius;
    // egui also paints the widget with the keyboard focus so, which gets its own ring
    // too, see `paint_focus_ring`
    w.active.bg_fill = layer(t.text, 0.32);
    w.active.weak_bg_fill = t.pressed;
    w.active.bg_stroke = no_edge;
    w.active.fg_stroke = Stroke::new(2.0, t.text);
    w.active.corner_radius = radius;
    w.open = w.hovered;
    v
}

/// The width of the ring around the widget with the keyboard focus.
const FOCUS_WIDTH: f32 = 2.0;
/// The room between the ring of the focus and its widget.
const FOCUS_GAP: f32 = 1.0;

/// Rings the widget with the keyboard focus in the text colour, so that the focus is told
/// apart from pressed, whose fill egui gives it as well.
fn paint_focus_ring(ui: &mut egui::Ui) {
    let ctx = ui.ctx();
    let Some(focused) = ctx.memory(|memory| memory.focused()) else {
        return;
    };
    let Some(widget) = ctx.read_response(focused) else {
        return;
    };
    let ring = widget.rect.expand(FOCUS_GAP);
    let clip = widget.interact_rect.expand(FOCUS_GAP + FOCUS_WIDTH);
    let radius = CONTROL_RADIUS + FOCUS_GAP as u8;
    let stroke = Stroke::new(FOCUS_WIDTH, ui.tokens().text);
    (ctx.layer_painter(widget.layer_id).with_clip_rect(clip)).rect_stroke(
        ring,
        radius,
        stroke,
        egui::StrokeKind::Outside,
    );
}

/// The colour of the `index`th trace of a view.
pub fn trace_color(visuals: &Visuals, index: usize) -> Color32 {
    let traces = &tokens(visuals).traces;
    traces.get(index).copied().unwrap_or_else(|| {
        // past the palette, hues spread by the golden ratio stay apart
        let golden_ratio = (5.0_f32.sqrt() - 1.0) / 2.0;
        let value = if visuals.dark_mode { 0.9 } else { 0.7 };
        egui::ecolor::Hsva::new(index as f32 * golden_ratio, 0.6, value, 1.0).into()
    })
}

/// The `index`th colour of the palette, wrapping around its distinct colours (the grey
/// is left out), e.g. for the values of states.
pub fn palette_color(visuals: &Visuals, index: usize) -> Color32 {
    let traces = &tokens(visuals).traces;
    traces[index % (traces.len() - 1)]
}

/// The grey of the palette, for values that should not stand out.
pub fn palette_grey(visuals: &Visuals) -> Color32 {
    tokens(visuals).traces[5]
}

/// The colour of log records of `level`.
pub fn level_color(visuals: &Visuals, level: LogLevel) -> Color32 {
    let tokens = tokens(visuals);
    match level {
        LogLevel::Error => tokens.error,
        LogLevel::Warn => tokens.warn,
        LogLevel::Info => tokens.ok,
        LogLevel::Debug => tokens.debug,
        LogLevel::Trace => tokens.trace,
    }
}

/// The color of the time cursor: light on the dark theme, dark on the light one.
pub fn cursor_color(visuals: &Visuals) -> Color32 {
    tokens(visuals).cursor
}

/// The colour of a mark drawn on the colour of a trace, e.g. the check of a checked
/// trace: dark in both themes, so that it reads on all the colours of the traces.
pub(crate) fn on_trace_color(visuals: &Visuals) -> Color32 {
    tokens(visuals).on_trace
}

/// The title of a panel or of a section of properties: small and strong in the weak text
/// color, in sentence case as written.
pub fn title(visuals: &Visuals, text: &str) -> egui::RichText {
    egui::RichText::new(text)
        .small()
        .strong()
        .color(tokens(visuals).text_weak)
}

/// The size of the names in [`segmented`], between the body and the small text.
const SEGMENT_TEXT: f32 = 12.0;

/// Chooses one of `options` by their names, side by side in a track with the chosen one
/// in the `selected` fill. Like Rerun's selectable toggle, the buttons are made as high as
/// the track leaves room for, so that their text is centered. Returns whether the choice
/// changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let t = tokens(ui.visuals());
    let mut changed = false;
    egui::Frame::NONE
        .fill(t.control)
        .corner_radius(CONTROL_RADIUS)
        .inner_margin(GAP_TIGHT)
        .show(ui, |ui| {
            // the track keeps the height of the other controls
            let height = ui.spacing().interact_size.y - 2.0 * GAP_TIGHT;
            ui.spacing_mut().interact_size.y = height;
            ui.spacing_mut().button_padding = egui::vec2(GAP_SMALL, 0.0);
            ui.spacing_mut().item_spacing.x = GAP_TIGHT;
            let widths = segment_widths(ui, options);
            ui.horizontal(|ui| {
                for (&(option, name), &width) in options.iter().zip(&widths) {
                    let chosen = *value == option;
                    let color = if chosen { t.text } else { t.text_weak };
                    let text = egui::RichText::new(name).size(SEGMENT_TEXT).color(color);
                    let button = egui::Button::new(text).corner_radius(CONTROL_RADIUS - 1);
                    // a name too long for a narrow panel is cut off
                    let button = hover_frame(button.truncate()).selected(chosen);
                    let response = ui
                        .allocate_ui_with_layout(
                            egui::vec2(width, height),
                            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                            |ui| ui.add(button),
                        )
                        .inner;
                    if response.clicked() && !chosen {
                        *value = option;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// The widths of the buttons of [`segmented`] for `options` in the room `ui` has left,
/// see [`share_widths`].
fn segment_widths<T>(ui: &egui::Ui, options: &[(T, &str)]) -> Vec<f32> {
    let count = options.len().max(1) as f32;
    let room = (ui.available_width() - GAP_TIGHT * (count - 1.0)).max(0.0);
    let font = FontId::proportional(SEGMENT_TEXT);
    let padding = 2.0 * (ui.spacing().button_padding.x + 1.0);
    let needed: Vec<f32> = options
        .iter()
        .map(|(_, name)| {
            let galley = (ui.painter()).layout_no_wrap(
                (*name).to_owned(),
                font.clone(),
                Color32::PLACEHOLDER,
            );
            galley.size().x + padding
        })
        .collect();
    share_widths(&needed, room)
}

/// Widths of buttons that `needed` these widths, sharing `room`: all equal while the
/// widest fits so, else the buttons that need more get their width and the others
/// share the rest equally. If they need more than the room, all are equal and cut off.
fn share_widths(needed: &[f32], room: f32) -> Vec<f32> {
    let equal = room / needed.len().max(1) as f32;
    if needed.iter().sum::<f32>() > room {
        return vec![equal; needed.len()];
    }
    let mut wide = vec![false; needed.len()];
    loop {
        let narrow = wide.iter().filter(|&&wide| !wide).count().max(1) as f32;
        let taken: f32 = (needed.iter().zip(&wide))
            .filter(|(_, wide)| **wide)
            .map(|(width, _)| width)
            .sum();
        let share = (room - taken) / narrow;
        let more: Vec<bool> = (needed.iter().zip(&wide))
            .map(|(&width, &wide)| wide || width > share)
            .collect();
        if more == wide {
            return (needed.iter().zip(&wide))
                .map(|(&width, &wide)| if wide { width } else { share })
                .collect();
        }
        wide = more;
    }
}

/// A row with the title of a section of a panel, and the buttons added by `add` on the
/// right, as high as the controls.
pub fn section_header(ui: &mut egui::Ui, text: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(CONTROL_HEIGHT);
        ui.label(title(ui.visuals(), text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

/// The caret of a part that can be shown or hidden, like Phosphor's caret: pointing
/// right while closed and turning down as it opens, as an icon of egui's
/// [`egui::collapsing_header::CollapsingState`].
pub fn paint_caret(ui: &mut egui::Ui, openness: f32, response: &egui::Response) {
    let color = ui.style().interact(response).fg_stroke.color;
    let center = response.rect.center();
    let turn = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
    let points = [
        egui::vec2(-1.75, -3.5),
        egui::vec2(1.75, 0.0),
        egui::vec2(-1.75, 3.5),
    ]
    .map(|point| center + turn * point)
    .to_vec();
    ui.painter()
        .add(egui::Shape::line(points, Stroke::new(1.25, color)));
}

/// A button with only `icon`, filled only while hovered, like the add buttons of the
/// panels.
pub fn icon_button(icon: &str) -> HoverFrame<'_> {
    hover_frame(egui::Button::new(icon))
}

/// `button` filled only while hovered or pressed.
pub fn hover_frame(button: egui::Button<'_>) -> HoverFrame<'_> {
    HoverFrame {
        button,
        selected: false,
    }
}

/// A button filled while `selected`, hovered or pressed, in place of egui's
/// [`egui::Button::selectable`].
pub fn selectable<'a>(selected: bool, atoms: impl egui::IntoAtoms<'a>) -> HoverFrame<'a> {
    hover_frame(egui::Button::new(atoms)).selected(selected)
}

/// [`selectable`] in place of egui's [`egui::Ui::selectable_value`]: sets `value` to
/// `option` when clicked.
pub(crate) fn selectable_value<'a, T: PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    option: T,
    atoms: impl egui::IntoAtoms<'a>,
) -> egui::Response {
    let mut response = ui.add(selectable(*value == option, atoms));
    if response.clicked() && *value != option {
        *value = option;
        response.mark_changed();
    }
    response
}

/// The line or frame `width` wide that marks where something dragged would be dropped,
/// in the strong text colour.
pub fn drop_stroke(visuals: &Visuals, width: f32) -> Stroke {
    Stroke::new(width, tokens(visuals).text)
}

/// Inverts the buttons added to `ui` next, for the one that asks for attention, like
/// Record while it could record: filled with the strong text, mixed a little toward
/// the background under the pointer and when pressed. Gives the colour for their label.
pub fn invert_buttons(ui: &mut egui::Ui) -> Color32 {
    let strong = ui.visuals().strong_text_color();
    let background = ui.visuals().panel_fill;
    let visuals = ui.visuals_mut();
    // a selected button takes this fill in every state
    visuals.selection.bg_fill = strong;
    let widgets = &mut visuals.widgets;
    for (state, mix) in [
        (&mut widgets.inactive, 0.0),
        (&mut widgets.hovered, 0.12),
        (&mut widgets.active, 0.24),
    ] {
        state.weak_bg_fill = strong.lerp_to_gamma(background, mix);
    }
    background
}

/// A button filled only while hovered or pressed, which keeps its content in place.
///
/// egui leaves out the room of the stroke along with the frame of a resting button
/// without one ([`egui::Button::frame_when_inactive`]), so its content moves by the
/// width of the stroke when it is hovered. This one keeps the frame, but invisible.
pub struct HoverFrame<'a> {
    button: egui::Button<'a>,
    selected: bool,
}

impl<'a> HoverFrame<'a> {
    /// Also filled while `selected`, in the look of what is chosen: the `selected` fill,
    /// without an edge.
    pub fn selected(self, selected: bool) -> Self {
        Self {
            button: self.button.selected(selected),
            selected,
        }
    }

    /// The button to add to `ui` next, e.g. for a [`egui::containers::menu::MenuButton`].
    pub fn button(self, ui: &egui::Ui) -> egui::Button<'a> {
        // the state egui paints the button in, from the previous frame
        let resting = ui
            .ctx()
            .read_response(ui.next_auto_id())
            .is_none_or(|r| r.widget_state() == egui::widget_style::WidgetState::Inactive);
        // the frame takes egui's invisible stroke, so it keeps its size in every state
        let button = self.button.frame(true).frame_when_inactive(true);
        if resting && !self.selected {
            button.fill(Color32::TRANSPARENT)
        } else {
            button
        }
    }
}

impl egui::Widget for HoverFrame<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let button = self.button(ui);
        ui.add(button)
    }
}

/// The room above and below the text of a table row.
const TABLE_ROW_PADDING: f32 = 10.0;

/// A table in `ui` with the look of all tables: no stripes, and the cells centered
/// vertically. [`TableLines`] draws the lines between its rows.
pub fn table(ui: &mut egui::Ui) -> egui_extras::TableBuilder<'_> {
    egui_extras::TableBuilder::new(ui)
        .striped(false)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
}

/// The height of a table row with `lines` lines of `style`.
pub fn table_row_height(ui: &egui::Ui, style: &TextStyle, lines: usize) -> f32 {
    let extra_lines = lines.saturating_sub(1) as f32 * ui.text_style_height(style);
    style.resolve(ui.style()).size + extra_lines + TABLE_ROW_PADDING
}

/// The lines between the rows of a table, which run across all its columns, and below
/// its header if it has one.
#[derive(Clone, Copy)]
pub struct TableLines {
    span: egui::Rangef,
    stroke: Stroke,
    header: bool,
    clip: egui::Rect,
}

impl TableLines {
    /// The lines of a table about to be built in `ui`. The borders of resizable columns
    /// of the table show only while hovered or dragged.
    pub fn new(ui: &mut egui::Ui, header: bool) -> Self {
        let lines = Self {
            span: ui.max_rect().x_range(),
            stroke: ui.visuals().widgets.noninteractive.bg_stroke,
            header,
            clip: egui::Rect::EVERYTHING,
        };
        ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::NONE;
        lines
    }

    /// The lines clipped to the scrolled `body` of the table, also of its clipped cells,
    /// and to the gap below the header.
    pub fn in_body(mut self, body: &egui::Ui) -> Self {
        self.clip = body.clip_rect();
        if self.header {
            self.clip.min.y -= body.spacing().item_spacing.y;
        }
        self
    }

    /// The lines across the columns of `widths`, which can be wider than the ui the
    /// table was built in, e.g. in a horizontal scroll area.
    pub fn across(mut self, widths: &[f32], spacing: f32) -> Self {
        let gaps = widths.len().saturating_sub(1) as f32 * spacing;
        let width = widths.iter().sum::<f32>() + gaps;
        self.span.max = self.span.max.max(self.span.min + width);
        self
    }

    /// Draws the line above the `row`th row of the body with `cell`, a cell of the row.
    /// The first row of a table without a header has none.
    pub fn above(&self, cell: &egui::Ui, row: usize) {
        if row == 0 && !self.header {
            return;
        }
        let y = cell.max_rect().top() - cell.spacing().item_spacing.y / 2.0;
        let mut painter = cell.painter().clone();
        painter.set_clip_rect(self.clip);
        painter.hline(self.span, y, self.stroke);
    }
}

/// The color of the grid lines of plots, which egui_plot fades for denser lines.
pub fn grid_color(visuals: &Visuals) -> Color32 {
    tokens(visuals).border_strong
}

/// `color` tinting a card, readable under text.
pub fn tint(visuals: &Visuals, color: Color32) -> Color32 {
    let t = tokens(visuals);
    t.card.lerp_to_gamma(color, t.tint)
}

/// `color` at the opacity of [`tint`], to wash over a card where it may overlap other
/// washes, which stay visible through it, e.g. the bars of histograms.
pub fn wash(visuals: &Visuals, color: Color32) -> Color32 {
    color.gamma_multiply(tokens(visuals).tint)
}

#[cfg(test)]
pub(crate) mod tests;
