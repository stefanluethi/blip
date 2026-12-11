//! Measurements of the traces of a plot over the shown window, like those of a digital
//! oscilloscope.

use super::{Formats, short_names};
use crate::store::numbers::{DisplayFormat, Number, SHOWN_DIGITS, format_significant};
use crate::store::query::{checked, reduce};
use crate::store::{Every, Pick, Store};
use crate::widgets::theme::{self, TokensExt};
use std::collections::BTreeMap;

named_enum! {
    /// What is measured of a trace.
    #[derive(
        serde::Deserialize, serde::Serialize, Clone, Copy, Default, PartialEq, Eq, Hash, Debug,
    )]
    pub enum Stat {
        Min => "Min",
        Max => "Max",
        PkPk => "Pk-Pk",
        #[default]
        Mean => "Mean",
        Rms => "RMS",
        StdDev => "Std dev",
        Frequency => "Frequency",
        Period => "Period",
        Duty => "Duty",
    }
}

impl Stat {
    /// The name in the measurements below the plot.
    pub(crate) fn short_name(self) -> &'static str {
        match self {
            Stat::Frequency => "Freq",
            stat => stat.name(),
        }
    }

    /// Whether it is measured from the full cycles of a trace.
    pub(crate) fn is_cyclic(self) -> bool {
        matches!(self, Stat::Frequency | Stat::Period | Stat::Duty)
    }

    /// What it measures, for a tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            Stat::Min => "The lowest value in the shown window",
            Stat::Max => "The highest value in the shown window",
            Stat::PkPk => "The highest minus the lowest value in the shown window",
            Stat::Mean => "The average over time, each value held until the next sample",
            Stat::Rms => "The root mean square over time, each value held until the next sample",
            Stat::StdDev => {
                "The standard deviation over time, each value held until the next sample"
            }
            Stat::Frequency => "Full cycles per second, from crossings of the mid level",
            Stat::Period => "The average length of a full cycle, from crossings of the mid level",
            Stat::Duty => "The part of the full cycles above the mid level",
        }
    }

    /// The value of this stat of `stats`, `None` if it has none, like a frequency
    /// without a full cycle.
    pub fn of(self, stats: &Stats) -> Option<f64> {
        match self {
            Stat::Min => Some(stats.min),
            Stat::Max => Some(stats.max),
            Stat::PkPk => Some(stats.max - stats.min),
            Stat::Mean => Some(stats.mean),
            Stat::Rms => Some(stats.rms),
            Stat::StdDev => Some(stats.std_dev),
            Stat::Frequency => stats.cycles.map(|(period, _)| 1.0 / period),
            Stat::Period => stats.cycles.map(|(period, _)| period),
            Stat::Duty => stats.cycles.map(|(_, duty)| duty),
        }
    }

    /// `value` of this stat written for a trace with `unit` whose values are written in
    /// `format`.
    pub fn format(self, value: f64, unit: Option<&str>, format: DisplayFormat) -> String {
        match self {
            Stat::Frequency => with_prefix(value, "Hz"),
            Stat::Period => with_prefix(value, "s"),
            Stat::Duty => format!("{} %", format_significant(value * 100.0, 3)),
            _ => super::with_unit(
                Number::Float(value).format(Some(SHOWN_DIGITS), format),
                unit,
            ),
        }
    }

    /// `value` of this stat with all its digits, for the hover of its chip, see
    /// [`Self::format`].
    fn format_exact(self, value: f64, unit: Option<&str>, format: DisplayFormat) -> String {
        let exact = |value: f64, format| Number::Float(value).format(None, format);
        match self {
            Stat::Frequency => super::with_unit(exact(value, DisplayFormat::Default), Some("Hz")),
            Stat::Period => super::with_unit(exact(value, DisplayFormat::Default), Some("s")),
            Stat::Duty => format!("{} %", exact(value * 100.0, DisplayFormat::Default)),
            _ => super::with_unit(exact(value, format), unit),
        }
    }
}

/// `value` in `unit` with an SI prefix that leaves one to three integer digits.
fn with_prefix(value: f64, unit: &str) -> String {
    const PREFIXES: [(f64, &str); 7] = [
        (1.0e9, "G"),
        (1.0e6, "M"),
        (1.0e3, "k"),
        (1.0, ""),
        (1.0e-3, "m"),
        (1.0e-6, "µ"),
        (1.0e-9, "n"),
    ];
    let (scale, prefix) = PREFIXES
        .into_iter()
        .find(|&(scale, _)| value.abs() >= scale)
        .unwrap_or(PREFIXES[PREFIXES.len() - 1]);
    format!(
        "{} {prefix}{unit}",
        format_significant(value / scale, SHOWN_DIGITS)
    )
}

/// A stat of a trace shown below a plot.
#[derive(serde::Deserialize, serde::Serialize, Clone, PartialEq, Debug)]
pub struct Measurement {
    pub trace: String,
    pub stat: Stat,
}

/// The traces a plot shows: their paths, names in the legend and indices, which pick
/// their colours.
pub(crate) type ShownTraces<'a> = [(&'a str, &'a str, usize)];

impl Measurement {
    /// A measurement to add after `measurements`: of the trace of the last one if it is
    /// still among `paths`, else of the first of `paths`, and of the next stat it has
    /// none of yet.
    fn next(measurements: &[Measurement], paths: &[&str]) -> Option<Self> {
        // the stats of a trace no longer shown start anew with the first shown trace
        let last = (measurements.last()).filter(|last| paths.contains(&last.trace.as_str()));
        let trace = (last.map(|last| last.trace.as_str())).or(paths.first().copied())?;
        let after = last.map_or(Stat::default() as usize, |last| last.stat as usize + 1);
        let stat = (0..Stat::ALL.len())
            .map(|offset| Stat::ALL[(after + offset) % Stat::ALL.len()])
            .find(|&stat| {
                !measurements
                    .iter()
                    .any(|other| other.trace == trace && other.stat == stat)
            })
            .unwrap_or_default();
        Some(Self {
            trace: trace.to_owned(),
            stat,
        })
    }
}

/// Shows a section of the properties to choose the stats shown below a plot of the
/// traces at `paths`, one per row, if there are traces or stats. Stats of traces no
/// longer shown are kept, greyed.
pub fn properties_ui(ui: &mut egui::Ui, measurements: &mut Vec<Measurement>, paths: &[&str]) {
    if paths.is_empty() && measurements.is_empty() {
        return;
    }
    let names = short_names(paths.iter().copied());
    let name_of = |path: &str| {
        paths
            .iter()
            .position(|&shown| shown == path)
            .map(|index| names[index])
    };
    super::properties_section(ui, "Stats", |ui| {
        let mut removed = None;
        for (index, measurement) in measurements.iter_mut().enumerate() {
            let name = name_of(&measurement.trace);
            let mut text = egui::RichText::new(
                name.unwrap_or_else(|| short_names([measurement.trace.as_str()])[0]),
            );
            if name.is_none() {
                text = text.color(ui.tokens().text_faint);
            }
            let hint = if name.is_some() {
                measurement.trace.clone()
            } else {
                format!("{} is not shown in the plot", measurement.trace)
            };
            egui::ComboBox::from_id_salt(("stat trace", index))
                .selected_text(text)
                .width(super::PROPERTY_LABEL_WIDTH)
                .show_ui(ui, |ui| {
                    for (&path, &name) in paths.iter().zip(&names) {
                        theme::selectable_value(ui, &mut measurement.trace, path.to_owned(), name)
                            .on_hover_text(path);
                    }
                })
                .response
                .on_hover_text(hint);
            ui.horizontal(|ui| {
                super::choice_combo(
                    ui,
                    ("stat", index),
                    Some(100.0),
                    &mut measurement.stat,
                    Stat::CHOICES,
                    Some(Stat::hint),
                )
                .on_hover_text(measurement.stat.hint());
                let remove = ui
                    .add(theme::icon_button(egui_phosphor::regular::MINUS))
                    .on_hover_text("Remove this stat");
                if remove.clicked() {
                    removed = Some(index);
                }
            });
            ui.end_row();
        }
        if let Some(index) = removed {
            measurements.remove(index);
        }
        let next = Measurement::next(measurements, paths);
        let add = egui::Button::new(format!("{} Add stat", egui_phosphor::regular::PLUS));
        let response = ui
            .add_enabled(next.is_some(), theme::hover_frame(add))
            .on_disabled_hover_text("Add traces to the plot first");
        if response.clicked()
            && let Some(next) = next
        {
            measurements.push(next);
        }
        ui.end_row();
    });
}

/// Shows `measurements` of the `shown` traces of a plot over the shown `window`, in
/// nanoseconds, side by side and wrapping, each in the colour of its trace. Those of
/// traces not shown are left out. `linear` tells for a path whether its curve runs
/// straight between samples.
pub(crate) fn measurements_ui(
    ui: &mut egui::Ui,
    measurements: &[Measurement],
    shown: &ShownTraces<'_>,
    (store, formats): (&dyn Store, &Formats),
    window: Option<(u64, u64)>,
    linear: impl Fn(&str) -> bool,
) {
    // the stats of each trace, computed once for all its measurements
    let mut stats: BTreeMap<&str, Option<Stats>> = BTreeMap::new();
    let samples = store.samples_version();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(theme::GAP_MEDIUM, theme::GAP_SMALL);
        for measurement in measurements {
            let Some(&(path, name, index)) =
                shown.iter().find(|(path, _, _)| *path == measurement.trace)
            else {
                continue;
            };
            let trace_stats = *stats.entry(path).or_insert_with(|| {
                let cycles = (measurements.iter())
                    .any(|other| other.trace == path && other.stat.is_cyclic());
                let edges = cycles.then(|| linear(path));
                // kept from frame to frame while the samples and the window stay the
                // same, e.g. while paused
                let window = window?;
                let id = ui.scope_id().with(("stats of", path));
                super::cached(ui, id, (samples, window, edges), || {
                    Stats::of(store, path, window, edges)
                })
            });
            let value = trace_stats.and_then(|stats| measurement.stat.of(&stats));
            let format = formats.of(path);
            let unit = store.unit(path);
            let text = value.map(|value| measurement.stat.format(value, unit, format));
            let color = theme::trace_color(ui.visuals(), index);
            let label = format!("{}({name})", measurement.stat.short_name());
            // the hover has the value with all its digits
            let exact = value
                .map(|value| measurement.stat.format_exact(value, unit, format))
                .filter(|exact| Some(exact) != text.as_ref())
                .map_or_else(String::new, |exact| format!("{exact}\n"));
            chip_ui(ui, measurement, color, &label, text.as_deref(), format)
                .on_hover_text(format!("{path}\n{exact}{}", measurement.stat.hint()));
        }
    });
}

/// The room around the contents of a measurement and between them, in points.
const CHIP_MARGIN: egui::Vec2 = egui::vec2(theme::GAP_MEDIUM, theme::GAP_TIGHT);
const CHIP_SPACING: f32 = theme::GAP_MEDIUM;
const DOT_SIZE: f32 = super::LEGEND_DOT_SIZE;

/// Shows a measurement as a dot in `color`, its `label` and its `value`, a dash without
/// one, in a slot as wide as the widest value it showed since it or its `format` last
/// changed, so that the measurements after it keep their place while it changes. It
/// goes on the next line as a whole if it does not fit.
fn chip_ui(
    ui: &mut egui::Ui,
    measurement: &Measurement,
    color: egui::Color32,
    label: &str,
    value: Option<&str>,
    format: DisplayFormat,
) -> egui::Response {
    let tokens = ui.tokens();
    let galley = |ui: &egui::Ui, text: egui::RichText| {
        egui::WidgetText::from(text).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        )
    };
    let label = galley(
        ui,
        egui::RichText::new(label).color(ui.visuals().weak_text_color()),
    );
    let value = galley(
        ui,
        match value {
            Some(value) => egui::RichText::new(value).strong(),
            None => egui::RichText::new("—").color(tokens.text_faint),
        },
    );
    let slot = format!("{} {:?} {format:?}", label.text(), measurement.stat);
    let id = ui
        .scope_id()
        .with(("stat width", &measurement.trace, measurement.stat));
    let value_width = super::sticky_width(ui.ctx(), id, slot, value.size().x);
    let inner = egui::vec2(
        DOT_SIZE + CHIP_SPACING + label.size().x + CHIP_SPACING + value_width,
        label.size().y.max(value.size().y),
    );
    let size = inner + 2.0 * CHIP_MARGIN;
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        let rect = egui::Rect::from_min_size(ui.max_rect().min, size);
        let content = rect.shrink2(CHIP_MARGIN);
        let dot = egui::pos2(content.left() + DOT_SIZE / 2.0, content.center().y);
        ui.painter().circle_filled(dot, DOT_SIZE / 2.0, color);
        let label_rect = egui::Rect::from_min_size(
            egui::pos2(
                content.left() + DOT_SIZE + CHIP_SPACING,
                content.center().y - label.size().y / 2.0,
            ),
            label.size(),
        );
        let value_rect = egui::Rect::from_min_size(
            egui::pos2(
                content.right() - value.size().x,
                content.center().y - value.size().y / 2.0,
            ),
            value.size(),
        );
        ui.put(label_rect, egui::Label::new(label));
        ui.put(value_rect, egui::Label::new(value));
        ui.allocate_rect(rect, egui::Sense::hover())
    })
    .inner
}

/// The stats of the samples of a trace in a window of time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stats {
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub rms: f64,
    pub std_dev: f64,
    /// The average length of the full cycles in seconds and the part of them that is
    /// high, `None` without a full cycle.
    pub cycles: Option<(f64, f64)>,
}

impl Stats {
    /// The stats of the trace at `path` of `store` within `window`, in nanoseconds. Each
    /// value holds until the next sample, also the one before the window into it. The
    /// newest sample holds for no time, as what follows it is unknown. Edges are found
    /// where the curve crosses the mid level, between samples if `edges` is
    /// `Some(true)`, i.e. the curve is linear, else at the sample after; none and no
    /// cycles if it is `None`. `None` without values.
    pub(crate) fn of(
        store: &dyn Store,
        path: &str,
        (start, end): (u64, u64),
        edges: Option<bool>,
    ) -> Option<Self> {
        let window = (start, end);
        let m4 = checked::m4(store, path, window, Every::All, 1)?;
        // nothing holds into the window without a sample after its start
        let next = store.at(path, start, Pick::AtOrAfter)?;
        let finite = |value: f64| Some(value).filter(|value| value.is_finite());
        let held = (next.time > start)
            .then(|| store.at(path, start, Pick::AtOrBefore))
            .flatten()
            .and_then(|sample| finite(sample.value.number().as_f64()));
        if m4.count.first()? + m4.gaps.first()? == 0 {
            // without samples in the window, the one before it holds over all of it
            let value = held?;
            let (rms, std_dev, cycles) = (value.abs(), 0.0, None);
            return Some(Self {
                min: value,
                max: value,
                mean: value,
                rms,
                std_dev,
                cycles,
            });
        }
        // the sample before the window counts in the min and max while it holds into it
        let held = held.filter(|_| end > start);
        let extreme = |selected: Option<(u64, Number)>, pick: fn(f64, f64) -> f64| {
            let value = selected.and_then(|(_, number)| finite(number.as_f64()));
            value.into_iter().chain(held).reduce(pick)
        };
        let (min, max) = (extreme(m4.min[0], f64::min)?, extreme(m4.max[0], f64::max)?);
        let [by_count, by_time] = reduce::moments(store, path, window, end)?;
        let sums = if by_time.weight > 0.0 {
            by_time
        } else {
            by_count
        };
        let (mean, variance) = sums.mean_variance()?;
        Some(Self {
            min,
            max,
            mean,
            rms: (variance + mean * mean).sqrt(),
            std_dev: variance.sqrt(),
            cycles: edges
                .and_then(|linear| reduce::cycles(store, path, window, (min, max), linear)),
        })
    }
}

#[cfg(test)]
mod tests;
