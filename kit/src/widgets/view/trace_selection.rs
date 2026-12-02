use crate::store::traces::{Samples, Trace, element_path};
use crate::store::{Store, Version, Window};
use crate::widgets::theme::{self, TokensExt};
use crate::widgets::view::{Selectable, ViewType};
use egui::{RichText, Ui};
use egui_phosphor::regular::{
    BRACKETS_CURLY, BRACKETS_SQUARE, CHECK_SQUARE, DOTS_THREE_VERTICAL, FUNNEL, HASH, LIGHTNING,
    LIST_BULLETS, MAGNIFYING_GLASS, PLUS, TEXT_AA, X,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Arrays with up to this many elements list each element for selection.
pub const MAX_LISTED_ELEMENTS: usize = 16;

/// The icon marking an action in the tree, in place of the type of a trace.
pub const ACTION_ICON: &str = LIGHTNING;

/// The icon marking the log records of a path in the tree, that of the log views.
pub const LOG_ICON: &str = LIST_BULLETS;

/// The key of the root of the tree, a wildcard of which picks all a view can show, see
/// [`ViewSelection::wildcards`].
pub const ROOT_KEY: &str = "";

/// What a view picks in the tree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Picks {
    pub view_type: ViewType,
    /// Whether the view picks whole records instead of traces, like a table of records.
    pub records: bool,
}

impl From<ViewType> for Picks {
    fn from(view_type: ViewType) -> Self {
        Self {
            view_type,
            records: false,
        }
    }
}

/// What is picked for a view in the tree.
pub struct ViewSelection<'a> {
    /// The paths of the picked traces, array elements, records, actions or logs.
    pub paths: &'a mut BTreeSet<String>,
    /// The keys of the branches that also pick what is added below them later. The key
    /// of a node is the segments leading to it, each after a "/", e.g. "/sensors/imu".
    pub wildcards: &'a mut BTreeSet<String>,
    pub picks: Picks,
}

/// Trace, action and log paths split into a tree at each "/", and trace paths also at
/// each "." between the fields of a record.
#[derive(Default)]
pub(crate) struct TraceTree<'a> {
    /// The trace if one ends at this node.
    pub trace: Option<Trace<'a>>,
    /// The path of the record if one ends at this node, i.e. its fields are below it.
    pub record: Option<&'a str>,
    /// The path of the action if one ends at this node.
    pub action: Option<&'a str>,
    /// Whether the action is shown by the view, but no outpost announces it.
    pub unannounced: bool,
    /// The path of the log records at this node, if any arrived.
    pub log: Option<&'a str>,
    /// Children by path segment, record fields with their leading ".", e.g. ".acc".
    pub children: BTreeMap<&'a str, TraceTree<'a>>,
}

impl<'a> TraceTree<'a> {
    pub fn build(traces: impl Iterator<Item = Trace<'a>>) -> Self {
        let mut root = Self::default();
        for trace in traces {
            if let Some(record) = record_path(trace) {
                root.node_mut(segments(record)).record = Some(record);
            }
            root.node_mut(trace_segments(trace)).trace = Some(trace);
        }
        root
    }

    /// Adds the actions at `paths`, which branch at each "/" only.
    pub(crate) fn add_actions(&mut self, paths: impl Iterator<Item = &'a str>) {
        for path in paths {
            self.node_mut(segments(path)).action = Some(path);
        }
    }

    /// Adds the actions at `paths` that a view shows but no outpost announces, so they
    /// can be unchecked.
    pub(crate) fn add_unannounced_actions(&mut self, paths: impl Iterator<Item = &'a str>) {
        for path in paths {
            let node = self.node_mut(segments(path));
            node.action = Some(path);
            node.unannounced = true;
        }
    }

    /// Adds the log records at `paths`, which branch at each "/" only.
    pub(crate) fn add_logs(&mut self, paths: impl Iterator<Item = &'a str>) {
        for path in paths {
            self.node_mut(segments(path)).log = Some(path);
        }
    }

    /// The node at `segments` below this one, added if missing.
    fn node_mut(&mut self, segments: impl Iterator<Item = &'a str>) -> &mut Self {
        let mut node = self;
        for segment in segments {
            node = node.children.entry(segment).or_default();
        }
        node
    }

    /// The node with `key` below this one, see [`ViewSelection::wildcards`].
    fn node(&self, key: &str) -> Option<&Self> {
        key.split('/')
            .filter(|segment| !segment.is_empty())
            .try_fold(self, |node, segment| node.children.get(segment))
    }

    /// Removes the fields of the records, so that records are picked as a whole.
    fn fold_records(&mut self) {
        if self.record.is_some() {
            self.children.retain(|segment, _| !segment.starts_with('.'));
        }
        for child in self.children.values_mut() {
            child.fold_records();
        }
    }

    /// Removes the traces, records, actions and logs of which a view picking `picks` can
    /// show nothing, and the branches left without any.
    pub(crate) fn retain_selectable(&mut self, picks: Picks) {
        if self.trace.is_some_and(|trace| {
            trace_picks(trace, picks).is_empty() && whole_array_pick(trace, picks).is_none()
        }) {
            self.trace = None;
        }
        if !picks.records {
            self.record = None;
        }
        self.action = self.action.filter(|_| picks.view_type.shows_actions());
        self.log = self.log.filter(|_| picks.view_type.shows_logs());
        self.children.retain(|_, child| {
            child.retain_selectable(picks);
            child.trace.is_some()
                || child.record.is_some()
                || child.action.is_some()
                || child.log.is_some()
                || !child.children.is_empty()
        });
    }

    pub(crate) fn is_record(&self) -> bool {
        self.record.is_some() || self.children.keys().any(|segment| segment.starts_with('.'))
    }

    /// The paths of all traces, records, actions and logs at and below this node that a
    /// view picking `picks` can show.
    fn paths(&self, picks: Picks) -> Vec<String> {
        self.trace
            .into_iter()
            .flat_map(|trace| trace_picks(trace, picks))
            .chain(self.record.filter(|_| picks.records).map(str::to_owned))
            .chain(
                self.action
                    .and_then(|path| action_path(path, picks.view_type)),
            )
            .chain(self.log.and_then(|path| log_path(path, picks.view_type)))
            .chain(self.children.values().flat_map(|child| child.paths(picks)))
            .collect()
    }
}

/// The segments of `path` between its "/".
fn segments(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|segment| !segment.is_empty())
}

/// The segments of the node of `trace` in the tree: those of its path between its "/",
/// then its record fields with their leading ".".
fn trace_segments(trace: Trace<'_>) -> impl Iterator<Item = &str> {
    let path = trace.path;
    let (name, fields) = path.split_at(trace.fields_start.unwrap_or(path.len()));
    let field_starts = fields.match_indices('.').map(|(start, _)| start);
    let field_ends = field_starts.clone().skip(1).chain([fields.len()]);
    let field_segments = field_starts
        .zip(field_ends)
        .map(|(start, end)| &fields[start..end]);
    segments(name).chain(field_segments)
}

/// The path of the record `trace` is a field of, e.g. "imu" for "imu.acc.z".
pub(crate) fn record_path(trace: Trace<'_>) -> Option<&str> {
    trace.fields_start.map(|start| &trace.path[..start])
}

/// Whether the node with `key` is below the node with `branch`.
fn key_is_below(key: &str, branch: &str) -> bool {
    key.strip_prefix(branch)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// Adds the paths a view picking `selection.picks` can show below its wildcards, so
/// that what is added to a branch later is picked as well.
pub(crate) fn expand_wildcards(store: &dyn Store, selection: ViewSelection<'_>) {
    if selection.wildcards.is_empty() {
        return;
    }
    let mut tree = TraceTree::build(store.all_traces());
    tree.add_actions(store.announced_actions().paths());
    tree.add_logs(store.logs_in(Window::NONE).data.paths());
    for key in selection.wildcards.iter() {
        if let Some(node) = tree.node(key) {
            selection.paths.extend(node.paths(selection.picks));
        }
    }
}

/// The icon of the type of `samples`.
pub(crate) fn type_icon(samples: &Samples) -> &'static str {
    match samples {
        Samples::Empty(_) | Samples::Numbers { .. } => HASH,
        Samples::Strings(_) => TEXT_AA,
        Samples::Arrays { .. } => BRACKETS_SQUARE,
    }
}

/// What is picked for a view while the tree is shown, see [`ViewSelection`].
struct Selection<'a> {
    paths: &'a mut BTreeSet<String>,
    /// The paths of the traces the view shows apart from the others, see
    /// [`ViewType::shows_apart`].
    apart: &'a BTreeSet<String>,
    wildcards: &'a mut BTreeSet<String>,
    picks: Picks,
    /// Whether only the traces matching a search are shown.
    searching: bool,
    /// The paths of the traces the view draws in the colours of the traces, in their
    /// order, see [`theme::trace_color`].
    colored: &'a [String],
    /// Whether the checks can be changed, else they only show what is picked.
    editable: bool,
}

impl Selection<'_> {
    /// Whether the branch with `key` also picks what is added below it later, as it or
    /// a branch above it is a wildcard.
    fn is_wildcard(&self, key: &str) -> bool {
        self.wildcards
            .iter()
            .any(|wildcard| wildcard == key || key_is_below(key, wildcard))
    }
}

/// What checking `paths` does besides picking them, in a view that shows some traces
/// apart from the others, see [`ViewType::shows_apart`].
fn apart_hint(selection: &Selection<'_>, paths: &[String]) -> Option<&'static str> {
    paths
        .iter()
        .any(|path| selection.apart.contains(path))
        .then_some("Replaces the other traces of this view")
}

/// The path of the branch with `key`, as the paths of the traces below it start, e.g.
/// "imu.acc" for "/imu/.acc".
fn branch_path(key: &str) -> String {
    key.trim_start_matches('/').replace("/.", ".")
}

/// Shows a checkbox labelled `label` for picking all `paths` of the node with `key`, and
/// a faint `icon` at the right end of the row: indeterminate if only some are picked,
/// and disabled if there are none. A checked trace the view draws in a colour fills its
/// box with the colour, so that the tree also shows which line is which. Checking a
/// `branch` also picks what is added below it later, unless only the traces matching a
/// search are shown; such a wildcard is marked at the end of the row. In views that show
/// one trace, a radio button picks one in place of the others. A long label is cut off
/// before the icon.
fn show_checkbox(
    ui: &mut Ui,
    label: &str,
    icon: Option<&str>,
    paths: &[String],
    key: &str,
    branch: bool,
    selection: &mut Selection<'_>,
) -> egui::Response {
    let picked_count = paths
        .iter()
        .filter(|path| selection.paths.contains(*path))
        .count();
    let all = !paths.is_empty() && picked_count == paths.len();
    let marked = branch && selection.is_wildcard(key);
    let radio = selection.picks.view_type.shows_one_trace() && paths.len() <= 1;
    let enabled = selection.editable && !paths.is_empty();
    let (mut response, icons) = with_icons(ui, icon, marked, |ui| {
        let response = if radio {
            ui.add_enabled(enabled, egui::RadioButton::new(all, label))
        } else {
            let mut checked = all;
            let checkbox = egui::Checkbox::new(&mut checked, label)
                .indeterminate(picked_count > 0 && picked_count < paths.len());
            ui.add_enabled(enabled, checkbox)
        };
        if let [path] = paths
            && all
            && !radio
            && let Some(index) = selection.colored.iter().position(|colored| colored == path)
        {
            paint_colored_check(ui, &response, theme::trace_color(ui.visuals(), index));
        }
        response
    });
    let wildcard = branch && !selection.searching;
    if branch {
        let state = if marked {
            Some("Also shows traces added here later")
        } else if wildcard && selection.editable {
            Some("Check to also show traces added later")
        } else {
            None
        };
        let path = branch_path(key);
        let hover = state.map_or_else(|| path.clone(), |state| format!("{path}\n{state}"));
        response = response.on_hover_text(&hover).on_disabled_hover_text(hover);
    }
    if response.clicked() {
        if all {
            // a wildcard at or above it would pick it again
            selection.wildcards.retain(|wildcard| {
                wildcard != key && !key_is_below(key, wildcard) && !key_is_below(wildcard, key)
            });
            for path in paths {
                selection.paths.remove(path);
            }
        } else {
            if selection.picks.view_type.shows_one_trace() {
                selection.paths.clear();
            }
            // what is shown apart and what is not are not shown together
            let apart = &selection.apart;
            let adds_apart = paths.iter().any(|path| apart.contains(path));
            selection
                .paths
                .retain(|path| apart.contains(path) == adds_apart);
            if adds_apart {
                // they would add what is not shown apart
                selection.wildcards.clear();
            }
            selection.paths.extend(paths.iter().cloned());
            if wildcard {
                // what was a wildcard below it is part of this one
                selection
                    .wildcards
                    .retain(|wildcard| !key_is_below(wildcard, key));
                selection.wildcards.insert(key.to_owned());
            }
        }
    }
    // the icons at the end of the row show the hover text of the row too
    match icons {
        Some(icons) => response | icons,
        None => response,
    }
}

/// Paints the box of the checked `checkbox` filled with `color`, with a dark check mark
/// that reads on all the colours of the traces.
fn paint_colored_check(ui: &Ui, checkbox: &egui::Response, color: egui::Color32) {
    let (small, big) = ui.spacing().icon_rectangles(checkbox.rect);
    let painter = ui.painter();
    painter.rect_filled(big, theme::CONTROL_RADIUS, color);
    let check = vec![
        egui::pos2(small.left(), small.center().y),
        egui::pos2(small.center().x, small.bottom()),
        egui::pos2(small.right(), small.top()),
    ];
    let mark = theme::on_trace_color(ui.visuals());
    painter.add(egui::Shape::line(check, egui::Stroke::new(1.5, mark)));
}

/// The mark of a branch that also picks what is added below it later.
const WILDCARD_MARK: &str = PLUS;

/// Shows the faint `icon` of the type of a row, if any, and the mark of a `wildcard`, at
/// the right end of the row, so that the names line up and read first, then what `add`
/// adds in the room left, its text cut off with an ellipsis. Returns what `add` returns
/// and the icons, if any.
fn with_icons<R>(
    ui: &mut Ui,
    icon: Option<&str>,
    wildcard: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> (R, Option<egui::Response>) {
    let color = ui.tokens().text_faint;
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.with_layout(layout, |ui| {
        ui.add_space(theme::GAP_SMALL);
        let mut icons = icon.map(|icon| ui.label(RichText::new(icon).color(color)));
        if wildcard {
            let mark = ui.label(RichText::new(WILDCARD_MARK).color(color).small());
            icons = Some(match icons {
                Some(icons) => icons | mark,
                None => mark,
            });
        }
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let inner = ui.with_layout(layout, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            add(ui)
        });
        (inner.inner, icons)
    })
    .inner
}

/// The indices of the element at `flat_index` of an array of `shape`, in row-major
/// order.
fn element_indices(shape: &[usize], mut flat_index: usize) -> Vec<usize> {
    let mut indices = vec![0; shape.len()];
    for (index, len) in indices.iter_mut().zip(shape).rev() {
        *index = flat_index % len;
        flat_index /= len;
    }
    indices
}

/// The paths of `trace` that a view of `view_type` can show along with other traces,
/// and so are picked with a branch: its own, those of its elements, or none.
pub(crate) fn trace_paths(trace: Trace<'_>, view_type: ViewType) -> Vec<String> {
    match (view_type.selectable(trace), &trace.samples) {
        (
            Selectable::Elements | Selectable::Array { elements: true },
            Samples::Arrays { shape, .. },
        ) => (0..shape.iter().product())
            .map(|flat_index| element_path(trace.path, &element_indices(shape, flat_index)))
            .collect(),
        (Selectable::No(_) | Selectable::Array { .. }, _) => vec![],
        _ => vec![trace.path.to_owned()],
    }
}

/// The path of `trace` if a view picking `picks` can show it as a whole array, see
/// [`Selectable::Array`].
fn whole_array_pick(trace: Trace<'_>, picks: Picks) -> Option<String> {
    (!picks.records && picks.view_type.shows_apart(trace)).then(|| trace.path.to_owned())
}

/// The paths of `trace` that a view picking `picks` can show, none if it picks records.
fn trace_picks(trace: Trace<'_>, picks: Picks) -> Vec<String> {
    if picks.records {
        vec![]
    } else {
        trace_paths(trace, picks.view_type)
    }
}

/// The path of the action at `path` if a view of `view_type` can show it.
fn action_path(path: &str, view_type: ViewType) -> Option<String> {
    view_type.shows_actions().then(|| path.to_owned())
}

/// The path of the log records at `path` if a view of `view_type` can show them.
fn log_path(path: &str, view_type: ViewType) -> Option<String> {
    view_type.shows_logs().then(|| path.to_owned())
}

/// What a row of the tree shows, owned so the rows are kept from frame to frame.
enum RowKind {
    /// A branch with what is below it, `paths` it picks as a whole.
    Branch {
        id: egui::Id,
        paths: Vec<String>,
        record: bool,
    },
    /// The trace at `path`, with a button to list its elements if it has an
    /// `elements` id.
    Trace {
        path: Box<str>,
        elements: Option<egui::Id>,
    },
    /// The whole array trace at the path, before its elements.
    Whole(Box<str>),
    /// An element of an array trace, its indices in the path from `label_start` on.
    Element {
        path: String,
        label_start: usize,
    },
    Record(Box<str>),
    Action {
        path: Box<str>,
        unannounced: bool,
    },
    /// The log records at the path.
    Log(Box<str>),
}

/// A row of the tree: a branch, a trace, an element of an array, a record, an action or
/// log records.
struct Row {
    depth: usize,
    label: Box<str>,
    /// The key of the node of the row, see [`ViewSelection::wildcards`].
    key: String,
    kind: RowKind,
}

/// What a row with a toggle of `id` shows below it, as it was left.
fn is_open(ctx: &egui::Context, id: egui::Id, default_open: bool) -> bool {
    egui::collapsing_header::CollapsingState::load_with_default_open(ctx, id, default_open)
        .is_open()
}

/// Adds the rows of the trace, the record, the action and the logs ending at `node` with
/// `key`, if any, labelled `label`, at `depth`.
fn leaf_rows(
    ui: &Ui,
    node: &TraceTree<'_>,
    (label, key): (&str, &str),
    depth: usize,
    picks: Picks,
    rows: &mut Vec<Row>,
) {
    let row = |kind| Row {
        depth,
        label: label.into(),
        key: key.to_owned(),
        kind,
    };
    if let Some(trace) = node.trace {
        let selectable = picks.view_type.selectable(trace);
        let listed = !picks.records
            && matches!(
                selectable,
                Selectable::Elements | Selectable::Array { elements: true }
            );
        let id = ui.make_persistent_id(("trace_array", trace.path));
        let elements = listed.then_some(id);
        rows.push(row(RowKind::Trace {
            path: trace.path.into(),
            elements,
        }));
        if listed && is_open(ui.ctx(), id, false) {
            let below = |label: &str, kind| Row {
                depth: depth + 1,
                label: label.into(),
                key: key.to_owned(),
                kind,
            };
            if matches!(selectable, Selectable::Array { .. }) {
                rows.push(below("whole array", RowKind::Whole(trace.path.into())));
            }
            for path in trace_paths(trace, picks.view_type) {
                let label_start = trace.path.len();
                rows.push(below("", RowKind::Element { path, label_start }));
            }
        }
    }
    if let Some(path) = node.record.filter(|_| picks.records) {
        rows.push(row(RowKind::Record(path.into())));
    }
    if let Some(path) = node.action {
        let unannounced = node.unannounced;
        rows.push(row(RowKind::Action {
            path: path.into(),
            unannounced,
        }));
    }
    if let Some(path) = node.log {
        rows.push(row(RowKind::Log(path.into())));
    }
}

/// Adds the rows of the children of `node` with the key `prefix` at `depth`: the
/// branches, and what is below those that are open, the traces, records, actions and
/// logs.
fn tree_rows(
    ui: &Ui,
    node: &TraceTree<'_>,
    prefix: &str,
    depth: usize,
    (picks, searching): (Picks, bool),
    rows: &mut Vec<Row>,
) {
    for (segment, child) in &node.children {
        let key = format!("{prefix}/{segment}");
        let label = segment.strip_prefix('.').unwrap_or(segment);
        if child.children.is_empty() {
            leaf_rows(ui, child, (label, &key), depth, picks, rows);
            continue;
        }
        // while searching, branches keep a separate open state, open by default
        let id = ui.make_persistent_id(("trace_tree", &key, searching));
        let open = is_open(ui.ctx(), id, true);
        rows.push(Row {
            depth,
            label: label.into(),
            key: key.clone(),
            kind: RowKind::Branch {
                id,
                paths: child.paths(picks),
                record: child.is_record(),
            },
        });
        if open {
            // a trace, an action or logs can also be the prefix of other paths
            leaf_rows(ui, child, (label, &key), depth + 1, picks, rows);
            tree_rows(ui, child, &key, depth + 1, (picks, searching), rows);
        }
    }
}

/// Id of the number of clicks on the toggles of the tree, which change its rows.
fn toggles_id() -> egui::Id {
    egui::Id::new("trace tree toggles")
}

/// Counts a change of the rows of the tree, so that they are made anew.
fn count_toggle(ctx: &egui::Context) {
    ctx.data_mut(|data| *data.get_temp_mut_or_default::<u64>(toggles_id()) += 1);
}

/// Id of a request to open or close all branches at and below a key, see
/// [`SubtreeRequest`].
fn subtree_request_id() -> egui::Id {
    egui::Id::new("trace tree subtree request")
}

/// A request to open or close the branches at and below `key`, all of them with
/// [`ROOT_KEY`], applied when the rows are made next.
#[derive(Clone, Default)]
struct SubtreeRequest {
    key: String,
    open: bool,
}

/// Asks to open or close all branches at and below `key` when the rows are made next.
fn request_subtree(ctx: &egui::Context, key: &str, open: bool) {
    let request = SubtreeRequest {
        key: key.to_owned(),
        open,
    };
    ctx.data_mut(|data| data.insert_temp(subtree_request_id(), request));
    count_toggle(ctx);
}

/// Opens or closes the branches below `node`, with the key `prefix`, that `request`
/// asks for, also those below closed ones.
fn apply_subtree_request(
    ui: &Ui,
    node: &TraceTree<'_>,
    prefix: &str,
    searching: bool,
    request: &SubtreeRequest,
) {
    for (segment, child) in &node.children {
        if child.children.is_empty() {
            continue;
        }
        let key = format!("{prefix}/{segment}");
        if key == request.key || key_is_below(&key, &request.key) {
            let id = ui.make_persistent_id(("trace_tree", &key, searching));
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                true,
            );
            state.set_open(request.open);
            state.store(ui.ctx());
        }
        apply_subtree_request(ui, child, &key, searching, request);
    }
}

/// Shows a button to show or hide what is below a row, whose state is under `id`. With
/// Alt, the branch `subtree` key opens or closes with all branches below it. Returns
/// the state, to change it with the keys.
fn toggle_ui(
    ui: &mut Ui,
    id: egui::Id,
    default_open: bool,
    subtree: Option<&str>,
) -> egui::collapsing_header::CollapsingState {
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let was_open = state.is_open();
    let response = state.show_toggle_button(ui, theme::paint_caret);
    // named for screen readers, as egui leaves it without a name
    let enabled = ui.is_enabled();
    let name = if was_open { "Collapse" } else { "Expand" };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    if response.clicked() {
        if let Some(key) = subtree.filter(|_| ui.input(|input| input.modifiers.alt)) {
            request_subtree(ui.ctx(), key, !was_open);
        } else {
            count_toggle(ui.ctx());
        }
    }
    if subtree.is_some() {
        response.on_hover_text("Alt+click to open or close all below it");
    }
    state.store(ui.ctx());
    state
}

/// Opens or closes the toggle `state` with the Right and Left keys while the row with
/// `row` has the focus, which then stay with the row.
fn arrow_keys(ui: &Ui, row: &egui::Response, state: &mut egui::collapsing_header::CollapsingState) {
    if !row.has_focus() {
        return;
    }
    let filter = egui::EventFilter {
        horizontal_arrows: true,
        ..Default::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(row.id, filter));
    let (left, right) = ui.input(|input| {
        (
            input.key_pressed(egui::Key::ArrowLeft),
            input.key_pressed(egui::Key::ArrowRight),
        )
    });
    if (left && state.is_open()) || (right && !state.is_open()) {
        state.set_open(right);
        state.store(ui.ctx());
        count_toggle(ui.ctx());
    }
}

/// What a view showing an array as a whole does with it, see [`Selectable::Array`].
const WHOLE_ARRAY_HINT: &str = "Plotted as a whole over the indices of its elements";

/// Shows `row` of a trace of `store`, indented by its depth.
fn row_ui(ui: &mut Ui, store: &dyn Store, row: &Row, selection: &mut Selection<'_>) {
    let (label, key) = (&*row.label, row.key.as_str());
    ui.horizontal(|ui| {
        let indent = ui.spacing().indent;
        ui.add_space(row.depth as f32 * indent);
        let toggle = match &row.kind {
            RowKind::Branch { id, .. } => Some((*id, true, Some(key))),
            RowKind::Trace { elements, .. } => elements.map(|id| (id, false, None)),
            _ => None,
        };
        let mut toggle = match toggle {
            Some((id, default_open, subtree)) => {
                // the toggle takes the indent without a gap, as in egui's headers
                let item_spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.x = 0.0;
                let state = toggle_ui(ui, id, default_open, subtree);
                ui.spacing_mut().item_spacing = item_spacing;
                Some(state)
            }
            // lined up with the checkboxes of the branches next to it
            None => {
                ui.add_space(indent);
                None
            }
        };
        let picks = selection.picks;
        let response = match &row.kind {
            RowKind::Branch { paths, record, .. } => {
                let icon = record.then_some(BRACKETS_CURLY);
                if picks.view_type.shows_one_trace() {
                    // a branch cannot be selected as one trace
                    let (label, _) = with_icons(ui, icon, false, |ui| ui.label(label));
                    label.on_hover_text(branch_path(key))
                } else {
                    show_checkbox(ui, label, icon, paths, key, true, selection)
                }
            }
            RowKind::Trace { path, .. } => {
                let Some(trace) = store.trace(path, Window::NONE).data else {
                    return;
                };
                let mut hover = super::trace_hover(store, trace);
                let paths = match picks.view_type.selectable(trace) {
                    _ if picks.records => {
                        hover.push_str("\nTables of records show records");
                        vec![]
                    }
                    Selectable::No(reason) => {
                        hover.push_str(&format!("\n{reason}"));
                        vec![]
                    }
                    Selectable::Array { elements: false } => {
                        hover.push_str(&format!("\n{WHOLE_ARRAY_HINT}"));
                        vec![trace.path.to_owned()]
                    }
                    _ => trace_paths(trace, picks.view_type),
                };
                if let Some(apart) = apart_hint(selection, &paths) {
                    hover.push_str(&format!("\n{apart}"));
                }
                let icon = Some(type_icon(trace.samples));
                show_checkbox(ui, label, icon, &paths, key, false, selection)
                    .on_hover_text(&hover)
                    .on_disabled_hover_text(hover)
            }
            RowKind::Whole(path) => {
                let paths = [path.to_string()];
                let mut hover = format!("{path}\n{WHOLE_ARRAY_HINT}");
                if let Some(apart) = apart_hint(selection, &paths) {
                    hover.push_str(&format!("\n{apart}"));
                }
                show_checkbox(ui, label, None, &paths, key, false, selection)
                    .on_hover_text(&hover)
                    .on_disabled_hover_text(hover)
            }
            RowKind::Element { path, label_start } => {
                let paths = std::slice::from_ref(path);
                show_checkbox(
                    ui,
                    &path[*label_start..],
                    None,
                    paths,
                    key,
                    false,
                    selection,
                )
                .on_hover_text(path)
            }
            RowKind::Record(path) => {
                let paths = [path.to_string()];
                show_checkbox(
                    ui,
                    label,
                    Some(BRACKETS_CURLY),
                    &paths,
                    key,
                    false,
                    selection,
                )
                .on_hover_text(format!("{path}\nRecord"))
            }
            RowKind::Action { path, unannounced } => {
                let paths = Vec::from_iter(action_path(path, picks.view_type));
                let mut hover = format!("{path}\nAction");
                if *unannounced {
                    hover.push_str(", not announced by any outpost");
                }
                if paths.is_empty() {
                    hover.push_str("\nOnly actions views show actions");
                }
                show_checkbox(ui, label, Some(ACTION_ICON), &paths, key, false, selection)
                    .on_hover_text(&hover)
                    .on_disabled_hover_text(hover)
            }
            RowKind::Log(path) => {
                let paths = Vec::from_iter(log_path(path, picks.view_type));
                let mut hover = format!("{path}\nLog records");
                if !store.logs_in(Window::NONE).data.has_path(path) {
                    hover.push_str(", none received yet");
                }
                if paths.is_empty() {
                    hover.push_str("\nOnly log views show log records");
                }
                show_checkbox(ui, label, Some(LOG_ICON), &paths, key, false, selection)
                    .on_hover_text(&hover)
                    .on_disabled_hover_text(hover)
            }
        };
        if let Some(state) = &mut toggle {
            arrow_keys(ui, &response, state);
        }
    });
}

/// Whether `path` contains each word of `search`, ignoring case.
fn matches(path: &str, search: &str) -> bool {
    if search.trim().is_empty() {
        return true;
    }
    let path = path.to_lowercase();
    search
        .to_lowercase()
        .split_whitespace()
        .all(|word| path.contains(word))
}

/// Id of the request to focus the search field, see [`request_search_focus`].
fn search_focus_id() -> egui::Id {
    egui::Id::new("trace search focus")
}

/// Asks to put the keyboard focus on the search field of the traces next time it is
/// shown, e.g. for Ctrl+F.
pub fn request_search_focus(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(search_focus_id(), true));
}

/// Shows a field to search the traces, actions and logs by `search`, with a button to
/// clear it, a toggle to show only those the selected view can show, `compatible_only`,
/// and one to show only those checked for it, `checked_only`, both disabled and shown
/// off unless the view is `filterable`, i.e. it shows any, and a menu to open or close
/// all branches of the tree.
pub fn search_ui(
    ui: &mut Ui,
    search: &mut String,
    compatible_only: &mut bool,
    checked_only: &mut bool,
    filterable: bool,
) {
    ui.horizontal(|ui| {
        // the buttons are squares as high as the field: the text, its margins and its
        // stroke, and room is left for them
        let margins = theme::FIELD_MARGIN.sum().y;
        let side = ui.text_style_height(&egui::TextStyle::Body) + margins + 2.0;
        let button_width = side + ui.spacing().item_spacing.x;
        let buttons = if search.is_empty() { 3.0 } else { 4.0 };
        // the id stays the same as the clear button comes and goes, to keep the focus
        let field = ui
            .add(
                theme::field(search)
                    .id_salt("trace_search")
                    .hint_text(format!("{MAGNIFYING_GLASS} Search paths"))
                    .desired_width(ui.available_width() - buttons * button_width),
            )
            .on_hover_text("Show only the traces, actions and logs whose path contains each word");
        if ui.data_mut(|data| data.remove_temp::<bool>(search_focus_id())) == Some(true) {
            field.request_focus();
        }
        ui.spacing_mut().button_padding.x = 0.0;
        let square = egui::Vec2::splat(field.rect.height());
        if !search.is_empty()
            && ui
                .add(theme::hover_frame(egui::Button::new(X).min_size(square)))
                .on_hover_text("Clear the search")
                .clicked()
        {
            search.clear();
        }
        let hint = if *compatible_only {
            "Showing only what the selected view can show, click to show all"
        } else {
            "Click to show only what the selected view can show"
        };
        let filter = theme::hover_frame(egui::Button::new(FUNNEL).min_size(square));
        let filter = filter.selected(*compatible_only && filterable);
        if ui
            .add_enabled(filterable, filter)
            .on_hover_text(hint)
            .on_disabled_hover_text("Select a view to show only what it can show")
            .clicked()
        {
            *compatible_only = !*compatible_only;
        }
        let hint = if *checked_only {
            "Showing only what is checked for the selected view, click to show all"
        } else {
            "Click to show only what is checked for the selected view"
        };
        let checked = theme::hover_frame(egui::Button::new(CHECK_SQUARE).min_size(square));
        let checked = checked.selected(*checked_only && filterable);
        if ui
            .add_enabled(filterable, checked)
            .on_hover_text(hint)
            .on_disabled_hover_text("Select a view to show only what is checked for it")
            .clicked()
        {
            *checked_only = !*checked_only;
        }
        let menu = theme::hover_frame(egui::Button::new(DOTS_THREE_VERTICAL).min_size(square));
        let menu = menu.button(ui);
        egui::containers::menu::MenuButton::from_button(menu)
            .ui(ui, |ui| {
                if ui.button("Expand all").clicked() {
                    request_subtree(ui.ctx(), ROOT_KEY, true);
                }
                if ui.button("Collapse all").clicked() {
                    request_subtree(ui.ctx(), ROOT_KEY, false);
                }
            })
            .0
            .on_hover_text("Open or close all folders of the tree");
    });
}

/// What the rows of the tree were made from: the paths of the store and the kinds of
/// its traces, the search, the filter, what the view picks, what is checked if only
/// that is shown, the actions it shows that no outpost announces and the clicks on the
/// toggles.
#[derive(Clone, PartialEq)]
struct RowsKey {
    paths: Version,
    kinds: u64,
    search: String,
    filter: Option<Picks>,
    picks: Picks,
    /// The checked paths, if only they are shown.
    checked: Option<Vec<String>>,
    unannounced: Vec<String>,
    /// The shown logs of paths without records, see [`show`].
    unreceived_logs: Vec<String>,
    toggles: u64,
}

/// The rows of the tree, or why there are none, and the paths of the traces the view
/// shows apart, kept from frame to frame until their [`RowsKey`] changes.
#[derive(Clone)]
struct Rows {
    key: RowsKey,
    rows: Arc<Vec<Row>>,
    empty: Option<&'static str>,
    apart: Arc<BTreeSet<String>>,
    /// What the view can pick in the store but the search or the filters leave out of
    /// the tree, to count the checked ones among them.
    left_out: Arc<BTreeSet<String>>,
}

impl<'a> TraceTree<'a> {
    /// The tree of all traces, actions and logs of `store` that match `search`, as a
    /// view picking `picks` picks them, with the actions and logs `key` adds.
    fn of_store(store: &'a dyn Store, search: &str, key: &'a RowsKey) -> Self {
        let mut tree = TraceTree::build(
            store
                .all_traces()
                .filter(|trace| matches(trace.path, search)),
        );
        tree.add_actions(
            store
                .announced_actions()
                .paths()
                .filter(|path| matches(path, search)),
        );
        tree.add_unannounced_actions(key.unannounced.iter().map(String::as_str));
        tree.add_logs(
            store
                .logs_in(Window::NONE)
                .data
                .paths()
                .filter(|path| matches(path, search)),
        );
        tree.add_logs(key.unreceived_logs.iter().map(String::as_str));
        if key.picks.records {
            tree.fold_records();
        }
        tree
    }

    /// Removes the traces, records, actions and logs none of the `checked` paths picks,
    /// and the branches left without any.
    fn retain_checked(&mut self, checked: &BTreeSet<String>) {
        if self
            .trace
            .is_some_and(|trace| !has_trace_or_element(checked, trace.path))
        {
            self.trace = None;
        }
        let unchecked = |path: &Option<&str>| path.is_some_and(|path| !checked.contains(path));
        if unchecked(&self.record) {
            self.record = None;
        }
        if unchecked(&self.action) {
            self.action = None;
        }
        if unchecked(&self.log) {
            self.log = None;
        }
        self.children.retain(|_, child| {
            child.retain_checked(checked);
            child.trace.is_some()
                || child.record.is_some()
                || child.action.is_some()
                || child.log.is_some()
                || !child.children.is_empty()
        });
    }

    /// All paths a view picking `picks` can check in the tree, also whole arrays.
    fn all_picks(&self, picks: Picks) -> BTreeSet<String> {
        fn add_whole_arrays(node: &TraceTree<'_>, picks: Picks, paths: &mut BTreeSet<String>) {
            paths.extend(node.trace.and_then(|trace| whole_array_pick(trace, picks)));
            for child in node.children.values() {
                add_whole_arrays(child, picks, paths);
            }
        }
        let mut paths: BTreeSet<String> = self.paths(picks).into_iter().collect();
        add_whole_arrays(self, picks, &mut paths);
        paths
    }
}

/// Whether `checked` has the trace at `path` or one of its elements.
fn has_trace_or_element(checked: &BTreeSet<String>, path: &str) -> bool {
    use std::ops::Bound;
    checked
        .range::<str, _>((Bound::Included(path), Bound::Unbounded))
        .take_while(|checked| checked.starts_with(path))
        .any(|checked| checked.len() == path.len() || checked[path.len()..].starts_with('['))
}

/// The rows of the tree for `key`, made anew only when it changed since the last
/// frame.
fn rows(ui: &Ui, store: &dyn Store, key: RowsKey) -> Rows {
    let id = ui.id().with("trace tree rows");
    if let Some(rows) = ui.data(|data| data.get_temp::<Rows>(id))
        && rows.key == key
    {
        return rows;
    }
    let search = key.search.as_str();
    let mut tree = TraceTree::of_store(store, search, &key);
    if let Some(picks) = key.filter {
        tree.retain_selectable(picks);
    }
    let checked = (key.checked.as_ref()).map(|checked| checked.iter().cloned().collect());
    if let Some(checked) = &checked {
        tree.retain_checked(checked);
    }
    let searching = !search.trim().is_empty();
    let left_out = if searching || key.filter.is_some() || checked.is_some() {
        let shown = tree.all_picks(key.picks);
        let all = TraceTree::of_store(store, "", &key).all_picks(key.picks);
        all.difference(&shown).cloned().collect()
    } else {
        BTreeSet::new()
    };
    let empty = tree
        .children
        .is_empty()
        .then(|| match (key.filter, searching) {
            _ if store.all_traces().next().is_none()
                && store.announced_actions().is_empty()
                && store.logs_in(Window::NONE).data.paths().next().is_none() =>
            {
                "No traces, actions or logs received"
            }
            _ if checked.as_ref().is_some_and(BTreeSet::is_empty) => {
                "Nothing is checked for the selected view"
            }
            _ if checked.is_some() && searching => "Nothing checked matches the search",
            _ if checked.is_some() => "Nothing checked can be shown by the selected view",
            (Some(_), true) => "Nothing the selected view can show matches the search",
            (Some(_), false) => "The selected view can show none of the traces, actions and logs",
            (None, _) => "Nothing matches the search",
        });
    let request = ui.data_mut(|data| data.remove_temp::<SubtreeRequest>(subtree_request_id()));
    if let Some(request) = request {
        apply_subtree_request(ui, &tree, "", searching, &request);
    }
    let mut rows = vec![];
    tree_rows(ui, &tree, "", 0, (key.picks, searching), &mut rows);
    let apart = (store.all_traces())
        .filter(|trace| key.picks.view_type.shows_apart(*trace))
        .map(|trace| trace.path.to_owned())
        .collect();
    let rows = Rows {
        key,
        rows: Arc::new(rows),
        empty,
        apart: Arc::new(apart),
        left_out: Arc::new(left_out),
    };
    ui.data_mut(|data| data.insert_temp(id, rows.clone()));
    rows
}

/// What the tree shows of the traces, actions and logs: those whose path matches
/// `search`, and, with a view, only those it can show if `compatible_only`, and only
/// those checked for it if `checked_only`.
#[derive(Clone, Copy, Default, Debug)]
pub struct TreeFilter<'a> {
    /// Words each shown path contains, ignoring case; all paths if empty.
    pub search: &'a str,
    /// Whether only what the selected view can show is shown.
    pub compatible_only: bool,
    /// Whether only what is checked for the selected view is shown.
    pub checked_only: bool,
}

/// The hint of how many checked paths the search or the filters hide, if any.
fn hidden_hint(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 checked trace is hidden by the search or the filter".to_owned()),
        _ => Some(format!(
            "{count} checked traces are hidden by the search or the filter"
        )),
    }
}

/// Shows the traces, the announced actions and the logs of `store` that `filter` lets
/// through, and what the view shows of them that did not arrive, in a scroll area as a
/// tree with checkboxes for what is picked for a view, filled with the colours of the
/// `colored` traces. The checkboxes are disabled unless the `selection` is `editable`;
/// the folders still open and close. Above the tree, a hint counts the checked paths
/// the filter hides. The rows are made anew only when what they show changed, and
/// only the rows in sight are laid out.
pub fn show(
    ui: &mut Ui,
    store: &dyn Store,
    filter: TreeFilter<'_>,
    selection: Option<ViewSelection<'_>>,
    colored: &[String],
    editable: bool,
) {
    let search = filter.search;
    let picks = selection.as_ref().map(|selection| selection.picks);
    // shown actions no outpost announces, copied apart from the selection edited below
    let unannounced: Vec<String> = match &selection {
        Some(selection) if selection.picks.view_type.shows_actions() => selection
            .paths
            .iter()
            .filter(|path| store.announced_actions().announcers(path).next().is_none())
            .filter(|path| matches(path, search))
            .cloned()
            .collect(),
        _ => vec![],
    };
    // the same for the shown logs of paths without records, e.g. of a layout opened
    // before they arrive, so that they can be unchecked
    let unreceived_logs: Vec<String> = match &selection {
        Some(selection) if selection.picks.view_type.shows_logs() => selection
            .paths
            .iter()
            .filter(|path| !store.logs_in(Window::NONE).data.has_path(path))
            .filter(|path| matches(path, search))
            .cloned()
            .collect(),
        _ => vec![],
    };
    let checked = match &selection {
        Some(selection) if filter.checked_only => Some(selection.paths.iter().cloned().collect()),
        _ => None,
    };
    let key = RowsKey {
        paths: store.paths_version(),
        kinds: store.kinds(),
        search: search.to_owned(),
        filter: picks.filter(|_| filter.compatible_only),
        picks: picks.unwrap_or(ViewType::Plot.into()),
        checked,
        unannounced,
        unreceived_logs,
        toggles: ui.data(|data| data.get_temp::<u64>(toggles_id()).unwrap_or(0)),
    };
    let rows = rows(ui, store, key);
    let hidden = selection.as_ref().map_or(0, |selection| {
        (selection.paths.iter())
            .filter(|path| rows.left_out.contains(*path))
            .count()
    });
    if let Some(hint) = hidden_hint(hidden) {
        theme::panel_hint(ui, &hint);
    }
    if let Some(empty) = rows.empty {
        theme::panel_hint(ui, empty);
        return;
    }
    let editable = editable && selection.is_some();
    let (mut no_paths, mut no_wildcards) = (BTreeSet::new(), BTreeSet::new());
    let view = selection.unwrap_or(ViewSelection {
        paths: &mut no_paths,
        wildcards: &mut no_wildcards,
        picks: ViewType::Plot.into(),
    });
    let mut selection = Selection {
        apart: &rows.apart,
        paths: view.paths,
        wildcards: view.wildcards,
        picks: view.picks,
        searching: !search.trim().is_empty(),
        colored,
        editable,
    };
    let row_height = ui.spacing().interact_size.y;
    egui::ScrollArea::vertical()
        .id_salt("traces")
        .auto_shrink([false, false])
        .show_rows(ui, row_height, rows.rows.len(), |ui, shown| {
            for row in &rows.rows[shown] {
                row_ui(ui, store, row, &mut selection);
            }
        });
}

#[cfg(test)]
mod tests;
