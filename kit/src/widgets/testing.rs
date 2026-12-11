//! The harness of the tests of the widgets, the workbench and the applications: a
//! harness in the theme, a view with what its context needs, and the pointer actions
//! the tests share. For tests only, see the feature `test-util`.

use super::theme;
use super::time::TimeRange;
use super::view::{Formats, Plots, ViewContext, Viewable};
use crate::store::MemoryStore;
use crate::store::actions::Invoker;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, HarnessBuilder};

/// A builder of a harness `size` points large in the theme, with frames 1/60 s apart,
/// fast enough for double clicks, and at most 60 frames in a run.
pub fn harness_builder<State>(size: egui::Vec2) -> HarnessBuilder<State> {
    Harness::builder()
        .with_context_setup(theme::install)
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
}

/// What a harness of a view keeps: the view, the store it shows and the rest of its
/// context.
pub struct ViewState<V> {
    pub view: V,
    pub model: MemoryStore,
    pub time: TimeRange,
    pub invoker: Invoker,
    pub plots: Plots,
    pub formats: Formats,
}

impl<V> ViewState<V> {
    /// `view` of `model`, with the other parts of the context empty.
    pub fn new(view: V, model: MemoryStore) -> Self {
        Self {
            view,
            model,
            time: TimeRange::default(),
            invoker: Invoker::default(),
            plots: Plots::default(),
            formats: Formats::default(),
        }
    }
}

/// Shows the view of `state`, or its title row if `titled`, with the time range
/// following the store.
pub fn view_ui<V: Viewable>(ui: &mut egui::Ui, state: &mut ViewState<V>, titled: bool) {
    state
        .time
        .update(&state.model, ui.input(|input| input.time));
    let mut context = ViewContext {
        store: &state.model,
        time: &mut state.time,
        invoker: &mut state.invoker,
        formats: &state.formats,
        titled,
        plots: &state.plots,
    };
    if titled {
        ui.horizontal(|ui| state.view.title_ui(ui, &mut context));
    } else {
        state.view.view(ui, &mut context);
    }
}

/// A harness of `size` showing `view` of `model`, or its title row if `titled`.
pub fn view_harness<V: Viewable + 'static>(
    view: V,
    model: MemoryStore,
    size: egui::Vec2,
    titled: bool,
) -> Harness<'static, ViewState<V>> {
    harness_builder(size).build_ui_state(
        move |ui, state: &mut ViewState<V>| view_ui(ui, state, titled),
        ViewState::new(view, model),
    )
}

/// Clicks the widget labelled `label` and runs two frames, also while a widget repaints
/// all the time.
pub fn click<State>(harness: &mut Harness<'_, State>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(2);
}

/// Presses and releases the pointer at `at`.
pub fn click_at<State>(harness: &mut Harness<'_, State>, at: egui::Pos2) {
    harness.hover_at(at);
    harness.run();
    harness.drag_at(at);
    harness.run();
    harness.drop_at(at);
    harness.run();
}

/// Drags the pointer from `from` to `to` in steps.
pub fn drag<State>(harness: &mut Harness<'_, State>, from: egui::Pos2, to: egui::Pos2) {
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    for step in 1..=5 {
        harness.hover_at(from + (to - from) * step as f32 / 5.0);
        harness.run();
    }
    harness.drop_at(to);
    harness.run();
}

/// Double clicks at `at`, without `drop_at`, which takes the pointer away.
pub fn double_click<State>(harness: &mut Harness<'_, State>, at: egui::Pos2) {
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false, true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
    }
}

/// Hovers at `at` and steps until a tooltip is open; panics if none opens in 10 s.
pub fn hover_tooltip<State>(harness: &mut Harness<'_, State>, at: egui::Pos2) {
    harness.hover_at(at);
    let deadline = harness.ctx.input(|input| input.time) + 10.0;
    while !tooltip_open(&harness.ctx) {
        assert!(
            harness.ctx.input(|input| input.time) < deadline,
            "no tooltip at {at:?}"
        );
        harness.step();
    }
    // until it has its size and place
    harness.run();
}

fn tooltip_open(ctx: &egui::Context) -> bool {
    let layers = ctx.memory(|memory| memory.areas().visible_layer_ids());
    layers
        .iter()
        .any(|layer| layer.order == egui::Order::Tooltip)
}

/// The rects painted in `shapes`, e.g. the frames of buttons and the marks of states.
pub fn painted_rects(shapes: &[egui::epaint::ClippedShape]) -> Vec<&egui::epaint::RectShape> {
    (shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .collect()
}
