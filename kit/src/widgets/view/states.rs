//! A states view: the values of traces over time as a row of coloured bands per
//! trace, one band for each run of equal values.

use super::Selectable;
use super::time_axis;
use super::tooltip::{Header, Label, Row, Tooltip, Value};
use super::{Formats, PropertiesContext, ViewContext, Viewable, cut_off, short_names, with_unit};
use crate::store::logs::LogLevel;
use crate::store::numbers::{DisplayFormat, Labels, Number, NumberKind, SHOWN_DIGITS};
use crate::store::{Datum, Pick, Run, Store, Trace, TraceKind, from};
use crate::widgets::theme::{self, TokensExt};
use crate::widgets::time::{TimeBase, seconds_since};
use egui::Color32;
use std::collections::BTreeSet;

/// Runs narrower than this many points next to each other are drawn as one band that
/// shows that the value changes too often to tell.
const MIN_RUN_WIDTH: f64 = 3.0;

/// The height in points of the edge in the full color on top of a band.
const BAND_EDGE: f64 = 2.0;
/// Approximate width of a character of a band label in points, to only label bands
/// wide enough for it.
const LABEL_CHAR_WIDTH: f64 = 8.0;

/// The values of the selected traces as states over time.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
#[serde(default)]
pub struct States {
    /// Paths of the shown traces.
    pub traces: BTreeSet<String>,
    /// Height of a band as a fraction of its row, the rest is the gap to the next row.
    pub band_height: f64,
    /// Whether the bands wide enough for their value are labelled with it.
    pub show_values: bool,
}

impl Default for States {
    fn default() -> Self {
        Self {
            traces: BTreeSet::new(),
            band_height: 0.8,
            show_values: true,
        }
    }
}

/// How the values of a trace are written: numbers in the display format, with the labels
/// the target declares.
#[derive(Clone, Copy)]
struct Written<'a> {
    format: DisplayFormat,
    labels: Option<&'a Labels>,
}

impl<'a> Written<'a> {
    fn of(store: &'a dyn Store, formats: &Formats, path: &str) -> Self {
        let labels = store.labels(path);
        let format = formats.format_of(path, labels.is_some());
        Self { format, labels }
    }

    /// The value its colour follows: the number, but for a label that is a log level
    /// name, which takes the level colour.
    fn label(&self, value: &Datum) -> String {
        let number = match value {
            Datum::Text(text) => return text.to_string(),
            value => value.number(),
        };
        let labels = self.labels.filter(|_| self.format == DisplayFormat::Labels);
        match labels.and_then(|labels| number.label(labels)) {
            Some(label) if level_named(label).is_some() => label.to_owned(),
            _ => number.to_string(),
        }
    }

    /// The value as shown, in the display format.
    fn text(&self, value: &Datum) -> String {
        match value {
            Datum::Text(text) => text.to_string(),
            value => (value.number()).format_labelled(Some(SHOWN_DIGITS), self.format, self.labels),
        }
    }

    /// The tooltip values of `value`: as [`Value::labelled`] for numbers and nulls.
    fn values(&self, value: &Datum, unit: Option<&str>) -> Vec<Value> {
        match value {
            Datum::Text(text) => vec![Value::text(with_unit(text.to_string(), unit))],
            value => Value::labelled(value.number(), SHOWN_DIGITS, self.format, unit, self.labels),
        }
    }
}

/// The row at the y coordinate `y` of `rows` rows, the first on top, if it is on one.
fn row_at(y: f64, rows: usize) -> Option<usize> {
    let row = (rows as f64 - 1.0 - y).round();
    (row >= 0.0 && row < rows as f64).then_some(row as usize)
}

/// The runs of the trace at `path` over `(a, b)` nanoseconds, from the sample before the
/// range to the one after it, so that the bands reach its edges. The newest sample of
/// the trace holds until the newest data, so the range reaches that when it holds the
/// newest sample. Neighbouring runs narrower than `min_width` nanoseconds merge.
fn runs(store: &dyn Store, path: &str, (a, b): (u64, u64), min_width: u64) -> Vec<Run> {
    let time = |t: Option<u64>, pick| Some(from(path).at(t?, pick).of(store).data?.time);
    let after = |t: u64| time(t.checked_add(1), Pick::AtOrAfter);
    let start = time(a.checked_sub(1), Pick::AtOrBefore).unwrap_or(a);
    let newest = store.time_span().map(|(_, newest)| newest);
    let stop = match after(b) {
        Some(next) if after(next).is_some() => next,
        _ => newest.unwrap_or(b),
    };
    let runs = from(path).range(start, stop).runs(min_width, usize::MAX);
    runs.of(store).data.map_or_else(Vec::new, |runs| runs.runs)
}

/// The log level that `name` names in any case.
fn level_named(name: &str) -> Option<LogLevel> {
    LogLevel::ALL
        .into_iter()
        .find(|level| level.as_str().eq_ignore_ascii_case(name))
}

/// The color of a band with the value `label`, a color of the trace palette, or `None`
/// for a false bool, whose band stays empty so that true reads as on. Log levels take
/// the colors they have in log views.
fn state_color(label: &str, is_bool: bool, visuals: &egui::Visuals) -> Option<Color32> {
    if let Some(level) = level_named(label) {
        return Some(theme::level_color(visuals, level));
    }
    let color = match label.parse::<i64>() {
        _ if is_bool && label == "false" => return None,
        _ if is_bool => theme::palette_color(visuals, 0),
        // consecutive integers, like the states of a state machine, get distinct colors
        Ok(number) => theme::palette_color(visuals, number.rem_euclid(1 << 16) as usize),
        Err(_) => theme::palette_color(visuals, (fnv1a(label) % (1 << 16)) as usize),
    };
    Some(color)
}

/// A hash of `text` that stays the same across runs, so values keep their colors.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The widest a name on the y axis gets, in points: the least thickness of the y axis
/// of the time plots, less the margins egui_plot leaves beside its labels.
const MAX_NAME_WIDTH: f32 = super::plotting::TIME_Y_AXIS_THICKNESS - 8.0;

impl States {
    /// Draws `runs` in the row centered at `y`, the last one up to `latest` seconds if it
    /// holds on, the values written as `written` says.
    fn plot_row(
        &self,
        runs: &[Run],
        written: Written<'_>,
        y: f64,
        (range, latest): ((f64, f64), f64),
        origin: u64,
        plot_ui: &mut egui_plot::PlotUi<'_>,
    ) {
        let visuals = plot_ui.ctx().global_style().visuals.clone();
        let [seconds_per_point, values_per_point] = plot_ui.transform().dvalue_dpos();
        let seconds_per_point = seconds_per_point.abs();
        // the edge in the full color on top of the quiet fill of a band
        let edge = BAND_EDGE * values_per_point.abs();
        // values only in bands high enough for their text
        let font = egui::TextStyle::Body.resolve(&plot_ui.ctx().global_style());
        let labelled =
            self.show_values && self.band_height / values_per_point.abs() >= f64::from(font.size);
        let (top, bottom) = (y + self.band_height / 2.0, y - self.band_height / 2.0);
        // nulls leave gaps
        for run in runs
            .iter()
            .filter(|run| run.value != Some(Datum::Number(Number::Null)))
        {
            let start = seconds_since(origin, run.start);
            let end = (run.end).map_or(latest.max(start), |end| seconds_since(origin, end));
            let (start, end) = (start.max(range.0), end.min(range.1));
            // runs too short to tell apart are grey
            let color = match &run.value {
                Some(value) => {
                    let is_bool = matches!(value, Datum::Number(Number::Bool(_)));
                    state_color(&written.label(value), is_bool, &visuals)
                }
                None => Some(theme::palette_grey(&visuals)),
            };
            let rect = |bottom: f64, top: f64, fill: Color32| {
                let corners = vec![[start, bottom], [end, bottom], [end, top], [start, top]];
                egui_plot::Polygon::new("", corners)
                    .fill_color(fill)
                    .stroke(egui::Stroke::NONE)
                    .allow_hover(false)
            };
            let text_color = match color {
                Some(color) => {
                    plot_ui.polygon(rect(bottom, top, theme::tint(&visuals, color)));
                    plot_ui.polygon(rect(top - edge, top, color));
                    visuals.text_color()
                }
                None => {
                    let line = visuals.tokens().border_strong;
                    plot_ui.polygon(rect(top - edge / 2.0, top, line));
                    visuals.weak_text_color()
                }
            };
            if labelled
                && let Some(label) = run.value.as_ref().map(|value| written.text(value))
                && (end - start) / seconds_per_point
                    > (label.chars().count() + 1) as f64 * LABEL_CHAR_WIDTH
            {
                let center = egui_plot::PlotPoint::new((start + end) / 2.0, y);
                plot_ui.text(
                    egui_plot::Text::new("", center, label)
                        .color(text_color)
                        .allow_hover(false),
                );
            }
        }
    }

    /// The tooltip with the values of the shown traces current at `t` nanoseconds, a
    /// faint dash for a trace without a sample then, and the description of the trace
    /// of the `row` under the pointer.
    fn tooltip(
        &self,
        store: &dyn Store,
        formats: &Formats,
        t: u64,
        (base, decimals): (TimeBase, usize),
        row: Option<usize>,
    ) -> Tooltip {
        let names = short_names(self.traces.iter().map(String::as_str));
        let rows = self
            .traces
            .iter()
            .zip(&names)
            .map(|(path, name)| {
                let written = Written::of(store, formats, path);
                let values = (from(path).at(t, Pick::AtOrBefore).of(store).data).map_or_else(
                    || vec![Value::missing()],
                    |sample| written.values(&sample.value, store.unit(path)),
                );
                Row::new(Label::Weak((*name).to_owned()), values)
            })
            .collect();
        let tooltip = Tooltip::new(Header::Text(base.format(t, decimals))).group(rows);
        match row.and_then(|row| Some((names.get(row)?, self.traces.iter().nth(row)?))) {
            Some((name, path)) => tooltip.describe(name, store.description(path)),
            None => tooltip,
        }
    }
}

impl super::ViewInfo for States {
    const NAME: &'static str = "States";
    const ICON: &'static str = egui_phosphor::regular::CHART_BAR_HORIZONTAL;

    fn selectable(trace: Trace<'_>) -> Selectable {
        match trace.kind {
            TraceKind::Numbers(NumberKind::Float)
            | TraceKind::Arrays {
                kind: Some(NumberKind::Float),
                ..
            } => Selectable::No("States show strings, bools and integers".into()),
            TraceKind::Arrays { shape, .. } => super::elements(shape),
            _ => Selectable::Trace,
        }
    }
}

impl Viewable for States {
    fn selection(&mut self) -> Option<(&mut BTreeSet<String>, bool)> {
        let records = false;
        Some((&mut self.traces, records))
    }

    fn view(&mut self, ui: &mut egui::Ui, context: &mut ViewContext<'_>) {
        let (store, formats, time) = (context.store, context.formats, &mut *context.time);
        // long names are cut off, so that the axis is as wide as that of other plots
        let width_of = |text: &str| super::text_size(ui, text, egui::TextStyle::Body).x;
        let names: Vec<String> = short_names(self.traces.iter().map(String::as_str))
            .into_iter()
            .map(|name| cut_off(name, MAX_NAME_WIDTH, width_of))
            .collect();
        let rows = names.len();
        // the first trace is the top row
        let row_y = move |row: usize| (rows - 1 - row) as f64;
        let id = ui.scope_id().with("states");
        let plot = time_axis::plot(id, time, ui.visuals())
            .show_grid([true, false])
            // the rows are set every frame, so the y axis offers no zoom
            .allow_axis_zoom_drag([true, false])
            .y_grid_spacer(move |_input| {
                (0..rows)
                    .map(|row| egui_plot::GridMark {
                        value: row_y(row),
                        step_size: 1.0,
                    })
                    .collect()
            })
            .custom_y_axes(vec![super::plotting::time_y_axis().formatter(
                move |mark, _range| {
                    let row = rows as f64 - 1.0 - mark.value;
                    names
                        .get(row.round() as usize)
                        .filter(|_| row >= 0.0 && row.fract() == 0.0)
                        .cloned()
                        .unwrap_or_default()
                },
            )]);

        let latest = time.latest();
        let response = time_axis::show(id, plot, ui, time, false, |plot_ui, axis| {
            plot_ui.set_plot_bounds_y(-0.5..=rows.max(1) as f64 - 0.5);
            let (Some(range), Some(shown), Some(latest)) = (axis.range, axis.timestamps(), latest)
            else {
                return;
            };
            let seconds_per_point = plot_ui.transform().dvalue_dpos()[0].abs();
            // narrower in whole nanoseconds as it is in seconds
            let min_width = (MIN_RUN_WIDTH * seconds_per_point * 1e9).ceil() as u64;
            for (row, path) in self.traces.iter().enumerate() {
                let runs = runs(store, path, shown, min_width);
                let written = Written::of(store, formats, path);
                let (y, origin) = (row_y(row), axis.origin);
                self.plot_row(&runs, written, y, (range, latest), origin, plot_ui);
            }
        });

        if self.traces.is_empty() {
            theme::hint_over(ui, response.frame, super::CHECK_TRACES);
        }
        if let Some(t) = response.hovered
            && !self.traces.is_empty()
        {
            let decimals = response.time_decimals();
            let row = response.hovered_y.and_then(|y| row_at(y, rows));
            response.response.on_hover_ui_at_pointer(|ui| {
                let t = response.axis.timestamp(t);
                self.tooltip(store, formats, t, (response.axis.base, decimals), row)
                    .ui(ui);
            });
        }
    }

    fn properties_ui(&mut self, ui: &mut egui::Ui, _context: &PropertiesContext<'_>) {
        super::properties_section(ui, "Bands", |ui| {
            super::property_label(ui, "Height");
            let height = egui::DragValue::new(&mut self.band_height)
                .range(0.2..=1.0)
                .speed(0.01)
                .fixed_decimals(2);
            ui.add(height)
                .on_hover_text("Height of a band as a fraction of its row");
            ui.end_row();
            super::checkbox_row(
                ui,
                "Values",
                &mut self.show_values,
                "Label the bands wide enough with their value",
            );
        });
    }
}

#[cfg(test)]
mod tests;
