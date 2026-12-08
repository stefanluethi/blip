//! The gauge of the memory a store takes: a chip with a bar in a bar of controls, and a
//! popup to choose the limit.

use crate::store::{Memory, Store};
use crate::widgets::theme::{self, TokensExt};
use crate::widgets::time::TimeBase;
use egui::{Popup, PopupCloseBehavior, RectAlign, RichText, TextStyle};

/// The width and height of the bar in the chip.
const BAR: (f32, f32) = (40.0, 4.0);
/// The width of the bar in the chip where the text is left out.
const BAR_NARROW: f32 = 56.0;

/// Shows the memory `store` takes against its limit as a chip with a bar, and opens a
/// popup to choose the limit of `sizes` (bytes). Returns the size chosen, if one was.
/// Shows nothing for a store that does not count its memory.
pub fn gauge(ui: &mut egui::Ui, store: &dyn Store, sizes: &[u64]) -> Option<u64> {
    let memory = store.memory()?;
    let kept = memory
        .dropped_before
        .and(store.time_span())
        .map(|(oldest, _)| (store.time_base().unwrap_or_default(), oldest));
    show(ui, memory, kept, sizes)
}

/// `kept` is the time base and the oldest time kept, while the store dropped data.
fn show(
    ui: &mut egui::Ui,
    memory: Memory,
    kept: Option<(TimeBase, u64)>,
    sizes: &[u64],
) -> Option<u64> {
    let (used, limit, unit) = amounts(memory.used, memory.limit);
    let amount = format!("{used} / {limit} {unit}");
    let since = kept.map(|(base, oldest)| format!("Kept since {}", base.format(oldest, 0)));
    let precise = kept.map(|(base, oldest)| base.format(oldest, 3));

    // the texts are laid out first, to see whether they fit
    let font = TextStyle::Monospace.resolve(ui.style());
    let width_of = |text: &str, font: egui::FontId| {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER);
        galley.size().x
    };
    let mut full = BAR.0 + theme::GAP_MEDIUM + width_of(&amount, font);
    if let Some(since) = &since {
        full += theme::GAP_MEDIUM + width_of(since, TextStyle::Body.resolve(ui.style()));
    }
    full += 2.0 * (theme::GAP + 1.0);
    let narrow = ui.available_width() < full;

    let id = ui.scope_id().with("memory gauge");
    let popup_id = id.with("popup");
    let selected = Popup::is_id_open(ui.ctx(), popup_id);
    let chip = theme::chip(ui, id, selected, |ui| {
        ui.spacing_mut().item_spacing.x = theme::GAP_MEDIUM;
        // the parts read left to right, also in a bar that lays out right to left
        let content = if narrow {
            BAR_NARROW
        } else {
            full - 2.0 * (theme::GAP + 1.0) + 1.0
        };
        let size = egui::vec2(content, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            let width = if narrow { BAR_NARROW } else { BAR.0 };
            bar(ui, width, BAR.1, 2, memory);
            if !narrow {
                ui.label(RichText::new(amount).monospace().weak());
                if let Some(since) = since {
                    ui.label(RichText::new(since).weak());
                }
            }
        });
    });
    chip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Memory"));
    let mut hover = format!("{used} / {limit} {unit} of memory in use by the samples and logs.");
    if let Some(time) = &precise {
        hover += &format!(" Data before {time} was dropped to stay within it.");
    }
    let chip = chip.on_hover_text(hover);

    Popup::from_toggle_button_response(&chip)
        .id(popup_id)
        .align(RectAlign::BOTTOM_END)
        .width(theme::POPUP_WIDTH)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.label(format!("{used} {unit} of {limit} {unit} in use"));
            let width = ui.available_width();
            bar(ui, width, 6.0, 3, memory);
            let names: Vec<String> = sizes
                .iter()
                .map(|&size| {
                    let (_, size, unit) = amounts(0, size);
                    format!("{size} {unit}")
                })
                .collect();
            let options: Vec<(u64, &str)> = sizes.iter().copied().zip(names.iter().map(String::as_str)).collect();
            let mut chosen = memory.limit;
            ui.horizontal(|ui| {
                ui.weak("Limit");
                theme::segmented(ui, &mut chosen, &options);
            });
            theme::panel_hint(
                ui,
                &match &precise {
                    Some(time) => format!("Data before {time} was dropped from the views; a saved recording keeps it."),
                    None => "When it is full, the oldest data goes from the views; a saved recording keeps it.".to_owned(),
                },
            );
            (chosen != memory.limit).then_some(chosen)
        })?
        .inner
}

/// The bar of the used share of the limit, `width` by `height` with the `radius`.
fn bar(ui: &mut egui::Ui, width: f32, height: f32, radius: u8, memory: Memory) {
    let tokens = ui.tokens();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let share = (memory.used as f64 / memory.limit.max(1) as f64).min(1.0) as f32;
    let used = egui::Rect::from_min_size(rect.min, egui::vec2(width * share, height));
    ui.painter().rect_filled(rect, radius, tokens.hover);
    // a fill under a pixel would still show as a sliver
    if used.width() >= 1.0 {
        ui.painter()
            .rect_filled(used, radius, ui.visuals().weak_text_color());
    }
}

/// The texts of `used` and `limit` bytes in the unit of the limit: GB from one GiB on,
/// else MB. The limit is a whole number or has one decimal (GB only); the used has one
/// decimal in GB and none in MB.
fn amounts(used: u64, limit: u64) -> (String, String, &'static str) {
    let (unit, name) = if limit >= 1 << 30 {
        (1u64 << 30, "GB")
    } else {
        (1 << 20, "MB")
    };
    let used = if name == "GB" {
        format!("{:.1}", used as f64 / unit as f64)
    } else {
        format!("{:.0}", used as f64 / unit as f64)
    };
    let limit = if limit.is_multiple_of(unit) || name == "MB" {
        format!("{:.0}", limit as f64 / unit as f64)
    } else {
        format!("{:.1}", limit as f64 / unit as f64)
    };
    (used, limit, name)
}

#[cfg(test)]
mod tests;
