//! The layout of the views in the center pane: nothing, a view, or a tree of groups
//! with the views as leaves. A group shows its children as tabs, stacked vertically or
//! side by side. A tab holds a view or a group.

mod file;
mod picker;
mod properties;

pub use file::{Group, GroupKind, Node};

use crate::store::Store;
use crate::widgets::theme::{self, TokensExt};
use crate::widgets::view::{
    PlotInfo, Plots, View, ViewContext, ViewId, ViewKind, ViewType, Viewable,
};
use egui_tiles::{Container, ContainerKind, Tile, TileId, Tree};
use picker::view_picker;
use std::collections::{HashMap, HashSet};

/// A side of a view or group in the center pane where its menu adds a view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Right,
    Bottom,
}

impl Side {
    /// The kind of group that stacks its children across this side.
    fn kind(self) -> GroupKind {
        match self {
            Side::Right => GroupKind::Horizontal,
            Side::Bottom => GroupKind::Vertical,
        }
    }
}

/// A view or group whose name is edited in a field on its title or tab, and the text of
/// the field.
struct Renaming {
    tile_id: TileId,
    name: String,
}

/// A change of the layout asked for in the center pane, applied after it is shown.
enum Action {
    /// Adds a view of a type at a side of a view.
    AddView(TileId, Side, ViewType),
    /// Adds a view of a type into an empty group.
    AddViewInto(TileId, ViewType),
    /// Adds a group of tabs with one empty tab at a side of a view or tab.
    AddEmptyGroup(TileId, Side),
    /// Adds an empty tab at the end of a group of tabs, the + of its tab bar.
    AddTab(TileId),
    Rename(TileId),
    Delete(TileId),
}

/// The layout from before the last delete, to undo it.
struct Undo {
    tree: Tree<View>,
    group_names: HashMap<TileId, String>,
    /// The view or group selected after undoing: the one deleted, or the one selected
    /// before the layout was cleared.
    selected: Option<TileId>,
    /// Tells this delete apart from the others, see [`Layout::undo_number`].
    number: u64,
}

/// What [`Layout::take_deleted`] names after [`Layout::clear`].
const ALL_VIEWS: &str = "all views";

/// How egui_tiles simplifies the layout: a group of tabs without tabs goes, a split of
/// one child is replaced by it and a split in one of the same direction joins it. A
/// group of tabs of one tab and an empty tab stay, as the user made them.
const SIMPLIFY: egui_tiles::SimplificationOptions = egui_tiles::SimplificationOptions {
    prune_empty_tabs: true,
    prune_single_child_containers: true,
    join_nested_linear_containers: true,
    ..egui_tiles::SimplificationOptions::OFF
};

/// Shows a field of at least `min_size` to edit `name`, which ends with Enter or a click
/// elsewhere, or with Escape to cancel. Returns whether to keep the name once it ended.
fn rename_field(ui: &mut egui::Ui, name: &mut String, min_size: egui::Vec2) -> Option<bool> {
    let field = theme::field(ui.visuals(), name)
        .min_size(min_size)
        .desired_width(min_size.x);
    theme::focused_edit(ui, field, "Name")
}

pub struct Layout {
    tree: Tree<View>,
    /// Names of the groups, the views carry their own names.
    group_names: HashMap<TileId, String>,
    /// The view or group selected by clicking it or its tab.
    selected: Option<TileId>,
    /// The view or group renamed on its title or tab.
    renaming: Option<Renaming>,
    /// The view or group whose name is edited in the properties panel and the text of
    /// the field, which may be blank while the name is not.
    properties_name: Option<(TileId, String)>,
    /// The layout from before the last delete, until it is undone or the layout changes
    /// otherwise.
    undo: Option<Undo>,
    /// The name of what was deleted last, until the app takes it.
    deleted: Option<String>,
    /// The number of the last delete kept to undo.
    deletes: u64,
}

/// An empty layout, which shows the view types to add the first view.
impl Default for Layout {
    fn default() -> Self {
        Self::from_saved(None)
    }
}

impl Layout {
    /// A layout of a group of tabs with one tab "Tab 1" holding a plot and a log view,
    /// the tab selected, for tests.
    #[cfg(any(test, feature = "test-util"))]
    pub fn with_plot_and_logs() -> Self {
        let group = |name: &str, kind, children| {
            Node::Group(Group {
                name: name.to_owned(),
                kind,
                children,
                shares: vec![],
                active: None,
            })
        };
        let views = [ViewType::Plot, ViewType::Logs]
            .map(|view_type| Node::View(View::new(view_type, format!("{} 1", view_type.name()))));
        let tab = group("Tab 1", GroupKind::Vertical, views.into());
        let mut layout = Self::from_saved(Some(group("Tabs", GroupKind::Tabs, vec![tab])));
        layout.select_named("Tab 1");
        layout
    }

    /// Restores a saved layout, see [`Self::to_saved`].
    pub fn from_saved(saved: Option<Node>) -> Self {
        let (tree, group_names) = file::load(saved);
        let mut layout = Self {
            tree,
            group_names,
            selected: None,
            renaming: None,
            properties_name: None,
            undo: None,
            deleted: None,
            deletes: 0,
        };
        layout.tidy();
        layout
    }

    /// The saved form of the layout: nothing if it is empty, else the view or the group
    /// that holds it all, to keep it, e.g. in a preset.
    pub fn to_saved(&self) -> Option<Node> {
        file::save(&self.tree, &self.group_names)
    }

    fn container(&self, tile_id: TileId) -> Option<&Container> {
        self.tree.tiles.get_container(tile_id)
    }

    fn container_mut(&mut self, tile_id: TileId) -> Option<&mut Container> {
        match self.tree.tiles.get_mut(tile_id) {
            Some(Tile::Container(container)) => Some(container),
            _ => None,
        }
    }

    fn view(&self, tile_id: TileId) -> Option<&View> {
        self.tree.tiles.get_pane(&tile_id)
    }

    fn parent(&self, tile_id: TileId) -> Option<TileId> {
        self.tree.tiles.parent_of(tile_id)
    }

    fn name(&self, tile_id: TileId) -> &str {
        match self.view(tile_id) {
            Some(view) => &view.name,
            None => self.group_names.get(&tile_id).map_or("", String::as_str),
        }
    }

    /// Starts renaming `tile_id` on its title or tab.
    fn start_rename(&mut self, tile_id: TileId) {
        let name = self.name(tile_id).to_owned();
        self.renaming = Some(Renaming { tile_id, name });
    }

    /// Ends renaming, giving the view or group its new name if `keep` and the name is
    /// not blank.
    fn end_rename(&mut self, keep: bool) {
        if let Some(Renaming { tile_id, name, .. }) = self.renaming.take()
            && keep
            && !name.trim().is_empty()
        {
            self.set_name(tile_id, name.trim().to_owned());
        }
    }

    fn set_name(&mut self, tile_id: TileId, name: String) {
        self.forget_undo();
        match self.tree.tiles.get_mut(tile_id) {
            Some(Tile::Pane(view)) => view.name = name,
            Some(Tile::Container(_)) => {
                self.group_names.insert(tile_id, name);
            }
            None => {}
        }
    }

    /// The selected view, if a view is selected.
    pub fn selected_view_mut(&mut self) -> Option<&mut View> {
        match self.tree.tiles.get_mut(self.selected?) {
            Some(Tile::Pane(view)) => Some(view),
            _ => None,
        }
    }

    /// Selects a view that shows traces, for tests of the traces panel.
    #[cfg(any(test, feature = "test-util"))]
    pub fn select_view_showing_traces(&mut self) {
        let view = self.tree.tiles.iter().find_map(|(&tile_id, tile)| {
            let traces = |view: &View| {
                let view_type = view.view_type();
                view.has_selection() && !view_type.shows_actions() && !view_type.shows_logs()
            };
            matches!(tile, Tile::Pane(view) if traces(view)).then_some(tile_id)
        });
        if let Some(view) = view {
            self.select(view);
        }
    }

    /// Selects the view or group named `name` and shows the tabs it is in, for the
    /// screenshots. Returns whether there is one.
    #[cfg(any(test, feature = "test-util"))]
    pub fn select_named(&mut self, name: &str) -> bool {
        let found = (self.tree.tiles.iter())
            .map(|(&tile_id, _)| tile_id)
            .find(|&tile_id| self.name(tile_id) == name);
        if let Some(tile_id) = found {
            self.select(tile_id);
        }
        found.is_some()
    }

    /// Selects a view or group and shows the tabs it is in.
    fn select(&mut self, tile_id: TileId) {
        self.selected = Some(tile_id);
        self.tree.make_active(|id, _| id == tile_id);
    }

    /// A name `"{base} {n}"` that no view or group has yet.
    fn unique_name(&self, base: &str) -> String {
        let names: HashSet<&str> = self
            .tree
            .tiles
            .tile_ids()
            .map(|tile_id| self.name(tile_id))
            .collect();
        super::unused_name(base, true, |name| names.contains(name))
    }

    /// Adds a new empty tab at the end of the group of tabs `group`, selects and opens it,
    /// returns its id.
    fn add_tab_to(&mut self, group: TileId) -> TileId {
        self.forget_undo();
        let name = self.unique_name("Tab");
        let tab = self.tree.tiles.insert_vertical_tile(vec![]);
        self.group_names.insert(tab, name);
        self.tree
            .move_tile_to_container(tab, group, usize::MAX, true);
        self.select(tab);
        tab
    }

    /// A new view of `view_type`, not yet in the layout.
    fn new_view(&mut self, view_type: ViewType) -> TileId {
        self.forget_undo();
        let name = self.unique_name(view_type.name());
        self.tree.tiles.insert_pane(View::new(view_type, name))
    }

    /// Adds a new view of `view_type` at the end of `group` and selects it, returns its
    /// id.
    fn add_view_into(&mut self, group: TileId, view_type: ViewType) -> TileId {
        let view = self.new_view(view_type);
        self.tree
            .move_tile_to_container(view, group, usize::MAX, true);
        self.select(view);
        self.tidy();
        view
    }

    /// Puts `new` in the place of `old`, in its group or as the whole layout. `new` does
    /// not hold `old` yet, so that the group of `old` is found.
    fn replace(&mut self, old: TileId, new: TileId) {
        if self.tree.root == Some(old) {
            self.tree.root = Some(new);
        } else if let Some(parent) = self.parent(old)
            && let Some(container) = self.container_mut(parent)
        {
            // `old` is a child of `parent`, so it is always replaced
            let _ = container.replace_child(old, new);
        }
    }

    /// Adds a new view of `view_type` and selects it: as the whole layout if it is empty,
    /// into the selected group, at the right of the selected view, or at the right of
    /// the whole layout if nothing is selected.
    pub fn add_view(&mut self, view_type: ViewType) {
        let Some(root) = self.tree.root else {
            let view = self.new_view(view_type);
            self.tree.root = Some(view);
            self.select(view);
            return;
        };
        match self.selected {
            Some(group) if self.container(group).is_some() => {
                self.add_view_into(group, view_type);
            }
            selected => {
                let view = self.new_view(view_type);
                self.place_beside(view, selected.unwrap_or(root), Side::Right);
            }
        }
    }

    /// Adds a new view of `view_type` at `side` of `target` and selects it, see
    /// [`Self::place_beside`]. Returns its id.
    fn add_view_beside(&mut self, target: TileId, side: Side, view_type: ViewType) -> TileId {
        let view = self.new_view(view_type);
        self.place_beside(view, target, side);
        view
    }

    /// Adds a new group of tabs with one empty tab at `side` of `target` and selects and
    /// opens the tab, see [`Self::place_beside`]. Returns the tab.
    fn add_empty_group_beside(&mut self, target: TileId, side: Side) -> TileId {
        self.forget_undo();
        let group_name = self.unique_name("Group");
        let group = self.tree.tiles.insert_tab_tile(vec![]);
        self.group_names.insert(group, group_name);
        let tab = self.add_tab_to(group);
        self.place_beside(group, target, side);
        self.select(tab);
        tab
    }

    /// Puts the new tile `new` at `side` of `target` and selects it. At the side of a
    /// view it goes next to the view if the group of the view splits along that side,
    /// else into a new split of both in the place of the view. At the side of a group,
    /// the side is that of the whole group: the group keeps its id, name and place.
    fn place_beside(&mut self, new: TileId, target: TileId, side: Side) {
        let parent = self.parent(target);
        let (group, index) = match self.container(target) {
            Some(container) => {
                let along = GroupKind::of(container) == side.kind();
                let small =
                    container.kind() != ContainerKind::Tabs && container.num_children() <= 1;
                // what is in the group moves down, unless it takes the new tile along its
                // own direction
                if !along && !small {
                    self.wrap_content(target);
                }
                if !along && let Some(container) = self.container_mut(target) {
                    container.set_kind(side.kind().container_kind());
                }
                (target, usize::MAX)
            }
            None => match parent.and_then(|parent| Some((parent, self.container(parent)?))) {
                Some((parent, group)) if GroupKind::of(group) == side.kind() => {
                    let index = group.children().position(|&id| id == target);
                    (parent, index.map_or(usize::MAX, |index| index + 1))
                }
                _ => {
                    let kind = side.kind().container_kind();
                    let split = self
                        .tree
                        .tiles
                        .insert_container(Container::new(kind, vec![]));
                    self.replace(target, split);
                    self.tree.move_tile_to_container(target, split, 0, true);
                    (split, usize::MAX)
                }
            },
        };
        self.tree.move_tile_to_container(new, group, index, true);
        self.select(new);
        self.tidy();
    }

    /// Moves the content of the group `group` one level down: into a new group "Group n"
    /// of the same kind, with its open tab and shares, which becomes the only child of
    /// `group`. Returns the new group.
    fn wrap_content(&mut self, group: TileId) -> TileId {
        let name = self.unique_name("Group");
        let Some(Tile::Container(content)) = self.tree.tiles.remove(group) else {
            return group;
        };
        let kind = content.kind();
        let inner = self.tree.tiles.insert_container(content);
        self.group_names.insert(inner, name);
        self.tree
            .tiles
            .insert(group, Tile::Container(Container::new(kind, vec![inner])));
        inner
    }

    /// Arranges the group `tile_id` as `kind`: shown as tabs, each of its children is a
    /// tab.
    fn set_group_kind(&mut self, tile_id: TileId, kind: GroupKind) {
        self.forget_undo();
        if let Some(container) = self.container_mut(tile_id) {
            container.set_kind(kind.container_kind());
        }
        self.tidy();
    }

    /// Keeps the layout as it is to undo a delete, selecting `selected` after the undo.
    fn keep_undo(&mut self, selected: Option<TileId>) {
        self.deletes += 1;
        self.undo = Some(Undo {
            tree: self.tree.clone(),
            group_names: self.group_names.clone(),
            selected,
            number: self.deletes,
        });
    }

    /// Forgets the layout kept to undo a delete, as a change after the delete would be
    /// lost by undoing it.
    fn forget_undo(&mut self) {
        self.undo = None;
    }

    /// Deletes a view or a group with everything in it, so that it can be undone, see
    /// [`Self::undo_delete`].
    fn delete(&mut self, tile_id: TileId) {
        if self.tree.tiles.get(tile_id).is_none() {
            return;
        }
        self.keep_undo(Some(tile_id));
        self.deleted = Some(self.name(tile_id).to_owned());
        self.remove(tile_id);
    }

    /// Deletes the selected view or group with everything in it, e.g. for the Delete
    /// key, if it shows in the tab shown. It can be undone with [`Self::undo_delete`].
    pub fn delete_selected(&mut self) {
        if let Some(selected) = self.selected
            && self.tree.active_tiles().contains(&selected)
        {
            self.delete(selected);
        }
    }

    /// Starts renaming the selected view or group in a field on its title or tab, e.g.
    /// for F2, and shows the tabs it is in.
    pub fn rename_selected(&mut self) {
        if let Some(selected) = self
            .selected
            .filter(|&selected| self.tree.tiles.get(selected).is_some())
        {
            self.select(selected);
            self.start_rename(selected);
        }
    }

    /// Deletes all views and tabs, leaving the empty layout that offers the view types
    /// to start again. It can be undone with [`Self::undo_delete`].
    pub fn clear(&mut self) {
        if self.tree.is_empty() {
            return;
        }
        let old = std::mem::take(self);
        self.deletes = old.deletes + 1;
        self.undo = Some(Undo {
            tree: old.tree,
            group_names: old.group_names,
            selected: old.selected,
            number: self.deletes,
        });
        self.deleted = Some(ALL_VIEWS.to_owned());
    }

    /// Whether a delete can be undone with [`Self::undo_delete`]: something was deleted
    /// and the layout has not changed since, other than by the views themselves.
    pub fn can_undo_delete(&self) -> bool {
        self.undo.is_some()
    }

    /// The number of the delete that [`Self::undo_delete`] undoes, if one can be undone:
    /// each delete has its own, e.g. to tell which of the toasts offering to undo a
    /// delete still can.
    pub fn undo_number(&self) -> Option<u64> {
        self.undo.as_ref().map(|undo| undo.number)
    }

    /// Brings back the layout from before the last delete of a view or group, or before
    /// [`Self::clear`], and selects what was deleted. The views that were not deleted
    /// keep what changed in them since, e.g. their traces. Does nothing if
    /// [`Self::can_undo_delete`] is false.
    pub fn undo_delete(&mut self) {
        let Some(mut undo) = self.undo.take() else {
            return;
        };
        let kept: Vec<TileId> = undo.tree.tiles.tile_ids().collect();
        let shown: HashSet<ViewId> = self.tree.tiles.tile_ids().map(view_id).collect();
        for tile_id in kept {
            if let Some(Tile::Pane(mut view)) = self.tree.tiles.remove(tile_id)
                && let Some(Tile::Pane(before)) = undo.tree.tiles.get_mut(tile_id)
            {
                // the links the delete dropped come back with the views, not one to a view
                // still shown, which the user took off since
                before.relink(|id| (!shown.contains(&id)).then_some(id));
                view.relink_as(before);
                *before = view;
            }
        }
        self.tree = undo.tree;
        self.group_names = undo.group_names;
        self.renaming = None;
        self.properties_name = None;
        self.deleted = None;
        self.selected = None;
        if let Some(selected) = undo.selected {
            self.select(selected);
        }
    }

    /// The name of the view or group deleted since the last call, or "all views" after
    /// [`Self::clear`], for the app to tell the user, e.g. "Deleted Plot 1", and to
    /// offer [`Self::undo_delete`].
    pub fn take_deleted(&mut self) -> Option<String> {
        self.deleted.take()
    }

    /// Removes a view or a group with everything in it, then tidies the layout, see
    /// [`Self::tidy`]. Removing the whole layout leaves the empty layout.
    fn remove(&mut self, tile_id: TileId) {
        self.tree.remove_recursively(tile_id);
        if self.tree.root == Some(tile_id) {
            self.tree.root = None;
        }
        // links to the removed views are dropped
        let kept: HashSet<ViewId> = self.tree.tiles.tile_ids().map(view_id).collect();
        for tile in self.tree.tiles.tiles_mut() {
            if let Tile::Pane(view) = tile {
                view.relink(|id| kept.contains(&id).then_some(id));
            }
        }
        self.tidy();
    }

    /// Simplifies the layout after a change, see [`SIMPLIFY`], names the groups it made
    /// and forgets the names, the selection and the renaming of what it left out. A new
    /// group is "Group n", but a split in a tab is named after the view the tab showed
    /// before: its first view other than the selected one, just added or dropped.
    fn tidy(&mut self) {
        self.tree.simplify(&SIMPLIFY);
        self.group_names
            .retain(|&id, _| self.tree.tiles.get(id).is_some());
        let unnamed: Vec<TileId> = (self.tree.tiles.iter())
            .filter(|&(id, tile)| {
                matches!(tile, Tile::Container(_)) && !self.group_names.contains_key(id)
            })
            .map(|(&id, _)| id)
            .collect();
        for group in unnamed {
            let in_tab = (self.parent(group).and_then(|parent| self.container(parent)))
                .is_some_and(|parent| parent.kind() == ContainerKind::Tabs);
            let first_view = match self.container(group) {
                Some(Container::Linear(split)) if in_tab => (split.children.iter())
                    .filter(|&&child| Some(child) != self.selected)
                    .find_map(|&child| self.view(child)),
                _ => None,
            };
            let name =
                first_view.map_or_else(|| self.unique_name("Group"), |view| view.name.clone());
            self.group_names.insert(group, name);
        }
        if self
            .selected
            .is_some_and(|id| self.tree.tiles.get(id).is_none())
        {
            self.selected = None;
        }
        // a view or group removed while its name was edited is no longer renamed
        if (self.renaming.as_ref())
            .is_some_and(|renaming| self.tree.tiles.get(renaming.tile_id).is_none())
        {
            self.renaming = None;
        }
    }

    /// Puts `dragged`, just dropped by egui_tiles onto the empty group `empty`, into it.
    /// egui_tiles puts it beside `empty`, or into a new group around `empty` in its place
    /// in `parent`, which goes again.
    fn fill(&mut self, empty: TileId, parent: Option<TileId>, dragged: TileId) {
        self.tree.move_tile_to_container(dragged, empty, 0, true);
        if let Some(wrapper) = self
            .parent(empty)
            .filter(|&wrapper| Some(wrapper) != parent)
        {
            self.replace(wrapper, empty);
            self.tree.tiles.remove(wrapper);
        }
    }

    /// The plot views of the layout in its order, with the y ranges they show.
    pub fn plots(&self, store: &dyn Store) -> Plots {
        let mut plots = vec![];
        let mut below: Vec<TileId> = self.tree.root().into_iter().collect();
        while let Some(tile_id) = below.pop() {
            match self.tree.tiles.get(tile_id) {
                Some(Tile::Pane(View {
                    name,
                    kind: ViewKind::Plot(plot),
                    ..
                })) => plots.push(PlotInfo {
                    id: view_id(tile_id),
                    name: name.clone(),
                    y_range: plot.shown_y(store),
                }),
                Some(Tile::Container(container)) => {
                    below.extend(container.children_vec().into_iter().rev());
                }
                _ => {}
            }
        }
        Plots(plots)
    }

    /// Gives each distribution linked to a plot the traces of the plot, with its wildcards
    /// and number formats, so that it shows what the plot shows. After unlinking, the
    /// distribution keeps them.
    pub fn take_linked_traces(&mut self) {
        let links: Vec<(TileId, TileId)> = (self.tree.tiles.iter())
            .filter_map(|(&tile_id, tile)| match tile {
                Tile::Pane(View {
                    kind: ViewKind::Distribution(distribution),
                    ..
                }) => Some((tile_id, tile_of(distribution.link?))),
                _ => None,
            })
            .collect();
        for (distribution, plot) in links {
            let Some(View {
                kind: ViewKind::Plot(plot),
                wildcards,
                formats,
                ..
            }) = self.view(plot)
            else {
                continue;
            };
            let taken = (plot.traces.clone(), wildcards.clone(), formats.clone());
            if let Some(Tile::Pane(view)) = self.tree.tiles.get_mut(distribution)
                && let ViewKind::Distribution(distribution) = &mut view.kind
            {
                (distribution.traces, view.wildcards, view.formats) = taken;
            }
        }
    }

    /// The name of the plot the selected view takes its traces from, if it is a
    /// distribution linked to a plot.
    pub fn selected_link(&self) -> Option<&str> {
        let Some(View {
            kind: ViewKind::Distribution(distribution),
            ..
        }) = self.view(self.selected?)
        else {
            return None;
        };
        match self.view(tile_of(distribution.link?))? {
            View {
                name,
                kind: ViewKind::Plot(_),
                ..
            } => Some(name),
            _ => None,
        }
    }

    /// Shows the views in the center pane.
    pub fn ui(&mut self, ui: &mut egui::Ui, context: &mut ViewContext<'_>) {
        self.take_linked_traces();
        if self.tree.is_empty() {
            // no tile holds the empty layout, the picker takes an id of its own
            if let Some(view_type) = view_picker(ui, ui.max_rect(), TileId::from_u64(0)) {
                self.add_view(view_type);
            }
            return;
        }

        // egui_tiles takes a group out of the tree while showing it, so what lies in a
        // group of tabs is looked up before
        let tabbed: HashSet<TileId> = (self.tree.tiles.iter())
            .filter_map(|(_, tile)| match tile {
                Tile::Container(Container::Tabs(tabs)) => Some(tabs.children.iter().copied()),
                _ => None,
            })
            .flatten()
            .collect();
        // the selected one, or the group of tabs whose card a view in a tab fills below the
        // tab bar; what else a tab holds lies inside the frame of its group. One in a tab
        // that is not open has no edge.
        let shown = self.tree.active_tiles();
        let edged = self.selected.filter(|selected| shown.contains(selected));
        let edged = edged.map(|selected| match self.parent(selected) {
            Some(group) if tabbed.contains(&selected) && self.container(selected).is_none() => {
                group
            }
            _ => selected,
        });
        // a view or tab dragged, and the empty group it is over but not inside it, which
        // egui_tiles would drop it beside, see `fill`
        let dragged = self.tree.dragged_id(ui.ctx());
        let pointer = ui.ctx().pointer_interact_pos();
        let over = |id| (self.tree.tiles.rect(id).zip(pointer)).is_some_and(|(r, p)| r.contains(p));
        let empty = (dragged.filter(|&dragged| !over(dragged)))
            .and_then(|_| {
                (self.tree.active_tiles().into_iter())
                    .find(|&id| over(id) && self.container(id).is_some_and(Container::is_empty))
            })
            .map(|empty| (empty, self.parent(empty)));
        let filled = empty.and_then(|(empty, _)| self.tree.tiles.rect(empty));
        let store = context.store;
        let plots = self.plots(store);
        let context = &mut ViewContext {
            store,
            time: &mut *context.time,
            invoker: &mut *context.invoker,
            formats: context.formats,
            // every view shows its title bar
            titled: true,
            plots: &plots,
        };
        let mut behavior = Behavior {
            context,
            group_names: &self.group_names,
            selected: &mut self.selected,
            renaming: &mut self.renaming,
            rename_ended: None,
            dropped: false,
            resized: false,
            dragged,
            filled,
            tabbed,
            edged,
            root: self.tree.root(),
            insets: Vec::new(),
            actions: Vec::new(),
        };
        self.tree.ui(&mut behavior, ui);
        let rename_ended = behavior.rename_ended;
        let (dropped, resized) = (behavior.dropped, behavior.resized);
        let insets = std::mem::take(&mut behavior.insets);
        let mut actions = std::mem::take(&mut behavior.actions);
        if dropped || resized {
            // undoing a delete would lose the drop or the new sizes
            self.forget_undo();
        }
        if dropped && let Some(dragged) = dragged {
            if let Some((empty, parent)) = empty {
                self.fill(empty, parent, dragged);
            }
            self.select(dragged);
        }
        self.tidy();
        if self.plots(store) != plots {
            // the views that follow a plot shown before it show its range in the next frame
            ui.ctx().request_repaint();
        }
        actions.extend(self.empty_groups_ui(ui, &insets));
        if let Some(keep) = rename_ended {
            self.end_rename(keep);
        }
        for action in actions {
            self.apply(action);
        }
    }

    /// Shows the types of views to add in the empty groups shown, like a new tab, inside
    /// `insets`, see [`Behavior::insets`].
    fn empty_groups_ui(&self, ui: &mut egui::Ui, insets: &[egui::Rect]) -> Vec<Action> {
        let mut actions = vec![];
        for tile_id in self.tree.active_tiles() {
            if !self.container(tile_id).is_some_and(Container::is_empty) {
                continue;
            }
            if let Some(rect) = self.tree.tiles.rect(tile_id)
                && let Some(view_type) = view_picker(ui, inset(insets, rect), tile_id)
            {
                actions.push(Action::AddViewInto(tile_id, view_type));
            }
        }
        actions
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::AddView(target, side, view_type) => {
                self.add_view_beside(target, side, view_type);
            }
            Action::AddViewInto(group, view_type) => {
                self.add_view_into(group, view_type);
            }
            Action::AddEmptyGroup(target, side) => {
                self.add_empty_group_beside(target, side);
            }
            Action::AddTab(group) => {
                self.add_tab_to(group);
            }
            Action::Rename(tile_id) => self.start_rename(tile_id),
            Action::Delete(tile_id) => self.delete(tile_id),
        }
    }
}

/// The id by which views refer to the view at `tile_id`.
fn view_id(tile_id: TileId) -> ViewId {
    ViewId(tile_id.0)
}

/// The tile of the view that `view` refers to, see [`view_id`].
fn tile_of(view: ViewId) -> TileId {
    TileId::from_u64(view.0)
}

/// The menu of a view or group, opened by a right click on its title or tab: views and
/// empty groups can be added at its sides, and it can be renamed or deleted.
fn tile_menu(ui: &mut egui::Ui, tile_id: TileId, actions: &mut Vec<Action>) {
    let sides = [
        (egui_phosphor::regular::COLUMNS, "Add right", Side::Right),
        (egui_phosphor::regular::ROWS, "Add below", Side::Bottom),
    ];
    for (icon, text, side) in sides {
        ui.menu_button(format!("{icon} {text}"), |ui| {
            for view_type in ViewType::all() {
                if ui
                    .button(format!("{} {}", view_type.icon(), view_type.name()))
                    .clicked()
                {
                    actions.push(Action::AddView(tile_id, side, view_type));
                }
            }
            ui.separator();
            let group = format!("{} Empty group", GroupKind::Tabs.icon());
            if ui.button(group).clicked() {
                actions.push(Action::AddEmptyGroup(tile_id, side));
            }
        });
    }
    ui.separator();
    if ui
        .button(format!("{} Rename", egui_phosphor::regular::PENCIL_SIMPLE))
        .clicked()
    {
        actions.push(Action::Rename(tile_id));
    }
    if ui
        .button(format!("{} Delete", egui_phosphor::regular::TRASH))
        .clicked()
    {
        actions.push(Action::Delete(tile_id));
    }
}

/// Shows the views of the layout in the center pane.
struct Behavior<'a, 'b> {
    context: &'a mut ViewContext<'b>,
    group_names: &'a HashMap<TileId, String>,
    selected: &'a mut Option<TileId>,
    /// The view or group renamed, see [`Layout::renaming`].
    renaming: &'a mut Option<Renaming>,
    /// Set when editing the title ends, whether to keep the name.
    rename_ended: Option<bool>,
    /// Set when egui_tiles dropped the dragged view or tab.
    dropped: bool,
    /// Set when the line between two views or groups was moved.
    resized: bool,
    /// The view or tab dragged, veiled in its place.
    dragged: Option<TileId>,
    /// The empty group the dragged one is over, which a drop fills, see [`Layout::fill`].
    filled: Option<egui::Rect>,
    /// The tabs of the groups shown as tabs, which lie below the tab bar of their group.
    /// A view among them is the lower part of the card of its group and shows its name
    /// on its tab only.
    tabbed: HashSet<TileId>,
    /// The tile with the edge of what is selected.
    edged: Option<TileId>,
    /// The root tile, which fills the pane and draws no frame.
    root: Option<TileId>,
    /// The areas inside the frames of the groups of tabs but the root whose open tab
    /// holds a group or is empty, below their tab bars, outer ones first. What the open
    /// tab holds lies inside, on the canvas, so that a group of tabs in it is a frame or
    /// card of its own, see [`inset`].
    insets: Vec<egui::Rect>,
    /// The changes chosen in the menus and on the titles of the views and tabs. A title
    /// clicked is renamed by one too, as the click may end another renaming, whose name
    /// is kept first.
    actions: Vec<Action>,
}

/// Height of the row of tabs at the top of a tab bar, see
/// [`egui_tiles::Behavior::tab_bar_height`].
const TAB_BAR_HEIGHT: f32 = theme::BAR_HEIGHT;

/// Height of the title bar of a view, which moves it by drag and drop.
const TITLE_BAR_HEIGHT: f32 = theme::BAR_HEIGHT;

/// The corners of a bar at the top of a card or frame, rounded as the card.
const TOP_CORNERS: egui::CornerRadius = egui::CornerRadius {
    nw: theme::CARD_RADIUS,
    ne: theme::CARD_RADIUS,
    sw: 0,
    se: 0,
};

/// The corners of a view in a tab, whose card goes on from the tab bar above it.
const BOTTOM_CORNERS: egui::CornerRadius = egui::CornerRadius {
    nw: 0,
    ne: 0,
    sw: theme::CARD_RADIUS,
    se: theme::CARD_RADIUS,
};

/// Size of the menu button at the right end of the title bar of a view.
const MENU_BUTTON_SIZE: f32 = 22.0;

/// Width of the dots of the menu button, which line up with the content of the view.
const MENU_DOTS_WIDTH: f32 = 12.0;

/// Size of the button that deletes a tab, at the right end of the tab.
const TAB_CLOSE_SIZE: f32 = 20.0;

/// Space between the title of a tab and the button that deletes it, and after it.
const TAB_CLOSE_GAP: f32 = theme::GAP_SMALL;

/// The least width left in a title row for what the view adds to it, like a legend.
const MIN_TITLE_EXTRA_WIDTH: f32 = 24.0;

impl Behavior<'_, '_> {
    /// Shows a field of at least `min_size` to edit the title of `tile_id` if it is
    /// being edited, ending with Enter or a click elsewhere, or Escape to cancel.
    /// Returns whether the field is shown.
    fn rename_ui(&mut self, ui: &mut egui::Ui, tile_id: TileId, min_size: egui::Vec2) -> bool {
        let Some(renaming) = self
            .renaming
            .as_mut()
            .filter(|renaming| renaming.tile_id == tile_id)
        else {
            return false;
        };
        if let Some(keep) = rename_field(ui, &mut renaming.name, min_size) {
            self.rename_ended = Some(keep);
        }
        true
    }
}

impl egui_tiles::Behavior<View> for Behavior<'_, '_> {
    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        tile_id: TileId,
        view: &mut View,
    ) -> egui_tiles::UiResponse {
        let card = inset(&self.insets, ui.max_rect());
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(card));
        // select the view on any click into it, also on clicks handled by its contents
        if ui.input(|i| i.pointer.primary_pressed()) && ui.rect_contains_pointer(card) {
            *self.selected = Some(tile_id);
        }
        let tokens = ui.tokens();
        // the fill tells the card from the canvas, only the selected one is edged; a view
        // in a tab is the lower part of the card of its group, its name is on the tab
        let tabbed = self.tabbed.contains(&tile_id);
        let (corners, bar_corners) = if tabbed {
            (BOTTOM_CORNERS, egui::CornerRadius::ZERO)
        } else {
            (egui::CornerRadius::from(theme::CARD_RADIUS), TOP_CORNERS)
        };
        ui.painter().rect_filled(card, corners, tokens.card);

        // the title bar drags the view, it is registered before the
        // title so that clicks on the title still rename the view
        let bar = card.with_max_y(card.top() + TITLE_BAR_HEIGHT);
        // the title bar of the selected view takes the fill of what is chosen, its card
        // the edge, see `paint_on_top_of_tile`
        if *self.selected == Some(tile_id) {
            ui.painter().rect_filled(bar, bar_corners, tokens.selected);
        }
        let bar = ui
            .interact(
                bar,
                ui.scope_id().with("title_bar"),
                egui::Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab);
        // the icon, the title and the menu button in a row, centred on the bar; the
        // button's frame reaches into the margin, so that its dots line up with the
        // content below
        let inset = ((MENU_BUTTON_SIZE - MENU_DOTS_WIDTH) / 2.0) as i8;
        let title = egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: theme::PADDING as i8,
                right: theme::PADDING as i8 - inset,
                top: ((TITLE_BAR_HEIGHT - MENU_BUTTON_SIZE) / 2.0) as i8,
                bottom: 0,
            })
            .show(ui, |ui| {
                let row = egui::vec2(ui.available_width(), MENU_BUTTON_SIZE);
                let right_to_left = egui::Layout::right_to_left(egui::Align::Center);
                ui.allocate_ui_with_layout(row, right_to_left, |ui| {
                    // little padding, so that the dots are centred in the button
                    ui.spacing_mut().button_padding =
                        egui::vec2(theme::GAP_SMALL, theme::GAP_TIGHT);
                    let icon = egui::RichText::new(egui_phosphor::regular::DOTS_THREE).size(16.0);
                    let button =
                        egui::Button::new(icon).min_size(egui::Vec2::splat(MENU_BUTTON_SIZE));
                    let button = theme::hover_frame(button).button(ui);
                    egui::containers::menu::MenuButton::from_button(button)
                        .ui(ui, |ui| tile_menu(ui, tile_id, &mut self.actions))
                        .0
                        .on_hover_text("Add a view next to this one, rename or delete it");
                    let left_to_right = egui::Layout::left_to_right(egui::Align::Center);
                    let rest = egui::vec2(ui.available_width(), MENU_BUTTON_SIZE);
                    ui.allocate_ui_with_layout(rest, left_to_right, |ui| {
                        ui.label(
                            egui::RichText::new(view.view_type().icon())
                                .color(ui.visuals().weak_text_color()),
                        );
                        let field_size = egui::vec2(ui.available_width(), 0.0);
                        if !tabbed && self.rename_ui(ui, tile_id, field_size) {
                            return None;
                        }
                        let title = (!tabbed).then(|| {
                            // not selectable, a drag on it moves the view and selects no text
                            let title = egui::Label::new(egui::RichText::new(&view.name).strong())
                                .selectable(false)
                                .truncate()
                                .sense(egui::Sense::click_and_drag());
                            let title = ui
                                .add(title)
                                .on_hover_cursor(egui::CursorIcon::Text)
                                .on_hover_text(
                                    "Click to rename, drag to move, right-click for more",
                                );
                            if title.clicked() {
                                self.actions.push(Action::Rename(tile_id));
                            }
                            title
                        });
                        // what the view adds, like a legend, cut off at the menu button,
                        // unless a long title leaves no room for it
                        let rest = ui
                            .available_rect_before_wrap()
                            .shrink2(egui::vec2(theme::GAP_SMALL, 0.0));
                        if rest.width() >= MIN_TITLE_EXTRA_WIDTH {
                            ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| {
                                ui.set_clip_rect(rest.intersect(ui.clip_rect()));
                                ui.spacing_mut().item_spacing.x = theme::GAP_SMALL;
                                view.title_ui(ui, self.context);
                            });
                        }
                        title
                    })
                    .inner
                })
                .inner
            })
            .inner;
        // the title lies on the bar and takes its right clicks and drags there
        let bar = match title {
            Some(title) => bar.union(title),
            None => bar,
        };
        bar.context_menu(|ui| tile_menu(ui, tile_id, &mut self.actions));

        egui::Frame::NONE
            .inner_margin(egui::Margin {
                top: theme::GAP_SMALL as i8,
                ..egui::Margin::same(theme::PADDING as i8)
            })
            .show(ui, |ui| {
                ui.push_id(tile_id, |ui| view.view(ui, self.context));
            });

        if bar.drag_started() {
            egui_tiles::UiResponse::DragStarted
        } else {
            egui_tiles::UiResponse::None
        }
    }

    fn tab_title_for_pane(&mut self, view: &View) -> egui::WidgetText {
        view.name.as_str().into()
    }

    fn tab_title_for_tile(
        &mut self,
        tiles: &egui_tiles::Tiles<View>,
        tile_id: TileId,
    ) -> egui::WidgetText {
        match tiles.get_pane(&tile_id) {
            Some(view) => self.tab_title_for_pane(view),
            None => (self.group_names.get(&tile_id))
                .map_or("", String::as_str)
                .into(),
        }
    }

    fn tab_ui(
        &mut self,
        tiles: &mut egui_tiles::Tiles<View>,
        ui: &mut egui::Ui,
        id: egui::Id,
        tile_id: TileId,
        state: &egui_tiles::TabState,
    ) -> egui::Response {
        // like the tab of egui_tiles, with room after the title for the button that
        // deletes the tab, so that the tab keeps its width when the button shows
        let text = self.tab_title_for_tile(tiles, tile_id);
        let font_id = egui::TextStyle::Button.resolve(ui.style());
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font_id);
        let margin = self.tab_title_spacing(ui.visuals());
        let width = margin + galley.size().x + TAB_CLOSE_GAP + TAB_CLOSE_SIZE + TAB_CLOSE_GAP;
        let (_, rect) = ui.allocate_space(egui::vec2(width, ui.available_height()));
        // the row is at the top of the bar, the gap below it belongs to what is below;
        // the space reaches above the bar, see `top_bar_right_ui`
        let top = rect.bottom() - self.tab_bar_height(ui.style());
        let rect = rect.with_min_y(top).with_max_y(top + TAB_BAR_HEIGHT);
        // with the id of egui_tiles, which drags the tab by it
        let response = ui.interact(rect, id, egui::Sense::click_and_drag());
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::Role::Button,
                ui.is_enabled(),
                state.active,
                galley.text(),
            )
        });
        // the dragged tab leaves a gap
        if ui.is_rect_visible(rect) && !state.is_being_dragged {
            let color = self.tab_text_color(ui.visuals(), tiles, tile_id, state);
            // the open tab looks chosen, as a selected button
            if state.active {
                let margin = (TAB_BAR_HEIGHT - theme::CONTROL_HEIGHT) / 2.0;
                let chosen = rect.shrink2(egui::vec2(theme::GAP_TIGHT, margin));
                let fill = ui.visuals().tokens().selected;
                ui.painter()
                    .rect_filled(chosen, theme::CONTROL_RADIUS, fill);
            }
            let title = rect.with_min_x(rect.left() + margin);
            let pos = egui::Align2::LEFT_CENTER
                .align_size_within_rect(galley.size(), title)
                .min;
            ui.painter().galley(pos, galley, color);
        }
        // a click on the open tab selects it, one on another opens it and keeps the
        // selection
        if response.clicked() && state.active {
            *self.selected = Some(tile_id);
        }
        let response = self.on_tab_button(tiles, tile_id, response);

        // the button that deletes the tab shows while the pointer is on the tab, after the
        // tab, so that it takes the clicks on it
        let renamed = (self.renaming.as_ref()).is_some_and(|renaming| renaming.tile_id == tile_id);
        if !renamed && ui.rect_contains_pointer(rect) {
            let close = egui::Align2::RIGHT_CENTER.align_size_within_rect(
                egui::Vec2::splat(TAB_CLOSE_SIZE),
                rect.shrink2(egui::vec2(TAB_CLOSE_GAP, 0.0)),
            );
            let layout = egui::Layout::centered_and_justified(egui::Direction::LeftToRight);
            let mut ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("close tab", tile_id))
                    .max_rect(close)
                    .layout(layout),
            );
            ui.spacing_mut().button_padding = egui::Vec2::splat(theme::GAP_TIGHT);
            let button = ui
                .add(theme::icon_button(egui_phosphor::regular::X))
                .on_hover_text("Delete this tab and its views");
            if button.clicked() {
                self.actions.push(Action::Delete(tile_id));
            }
        }
        response
    }

    fn on_tab_button(
        &mut self,
        _tiles: &mut egui_tiles::Tiles<View>,
        tile_id: TileId,
        response: egui::Response,
    ) -> egui::Response {
        // a double click renames the tab, a click on the open tab selects it in `tab_ui`
        if response.double_clicked() {
            self.actions.push(Action::Rename(tile_id));
            *self.selected = Some(tile_id);
        }
        let response =
            response.on_hover_text("Double-click to rename, drag to move, right-click for more");
        response.context_menu(|ui| tile_menu(ui, tile_id, &mut self.actions));

        // what a tab holds is renamed on its tab, a view too, as its title row leaves out
        // the name
        if (self.renaming.as_ref()).is_some_and(|renaming| renaming.tile_id == tile_id) {
            // over the tab, which egui_tiles draws as a whole
            let rect = response.rect;
            egui::Area::new(response.id.with("rename"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.left_top())
                .show(&response.ctx, |ui| {
                    let min_size = egui::vec2(rect.width().max(120.0), rect.height());
                    self.rename_ui(ui, tile_id, min_size);
                });
        }
        response
    }

    fn paint_on_top_of_tile(
        &self,
        painter: &egui::Painter,
        style: &egui::Style,
        tile_id: TileId,
        rect: egui::Rect,
    ) {
        let tokens = style.visuals.tokens();
        let rect = inset(&self.insets, rect);
        // the one chosen thing with an edge
        if self.edged == Some(tile_id) {
            let stroke = egui::Stroke::new(1.0, tokens.text_faint);
            painter.rect_stroke(rect, theme::CARD_RADIUS, stroke, egui::StrokeKind::Inside);
        }
        // the dragged one veiled in its place as one layer, in place of the square one of
        // egui_tiles, see `dragged_overlay_color`; every group has a name
        if self.dragged == Some(tile_id) {
            let view = !self.group_names.contains_key(&tile_id);
            let corners = if view && self.tabbed.contains(&tile_id) {
                BOTTOM_CORNERS
            } else {
                egui::CornerRadius::from(theme::CARD_RADIUS)
            };
            painter.rect_filled(rect, corners, tokens.canvas.gamma_multiply(0.6));
        }
    }

    fn gap_width(&self, _style: &egui::Style) -> f32 {
        theme::GAP
    }

    fn tab_bar_height(&self, _style: &egui::Style) -> f32 {
        // the row of tabs, then a gap that joins the open view to the row, or shows the
        // canvas above a group in the open tab, inside the frame
        TAB_BAR_HEIGHT + theme::GAP_SMALL
    }

    fn top_bar_right_ui(
        &mut self,
        tiles: &egui_tiles::Tiles<View>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        _tabs: &egui_tiles::Tabs,
        _scroll_offset: &mut f32,
    ) {
        // the tabs end at the right of the card, see `tab_bar_left_ui`
        if let Some(group) = tiles.rect(tile_id) {
            ui.add_space(group.right() - inset(&self.insets, group).right());
            // egui_tiles centres its scroll arrows in the bar, the row and the gap below:
            // reaching the gap's height above the bar centres them on the row
            let x = ui.cursor().max.x;
            let above = group.top() - theme::GAP_SMALL..=group.top();
            let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing.x);
            ui.advance_cursor_after_rect(egui::Rect::from_x_y_ranges(x..=x, above));
            ui.spacing_mut().item_spacing.x = spacing;
        }
    }

    fn tab_bar_left_ui(
        &mut self,
        tiles: &egui_tiles::Tiles<View>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        tabs: &egui_tiles::Tabs,
    ) {
        // the bar is the top of the card of the group, inside the group around it: joined
        // to the open view, or the header of a frame around a group or an empty tab, which
        // lies inset in the frame on the canvas, so that it shows what the tab holds. The
        // root fills the pane, which bounds it: its bar is a card of its own.
        if let Some(group) = tiles.rect(tile_id) {
            let card = inset(&self.insets, group);
            let below = card.top() + self.tab_bar_height(ui.style());
            let tokens = ui.tokens();
            let bar = card.with_max_y(card.top() + TAB_BAR_HEIGHT);
            if (tabs.active.and_then(|open| tiles.get_container(open))).is_none() {
                ui.painter()
                    .rect_filled(card.with_max_y(below), TOP_CORNERS, tokens.card);
            } else if self.root == Some(tile_id) {
                ui.painter()
                    .rect_filled(bar, theme::CARD_RADIUS, tokens.card);
            } else {
                ui.painter().rect_filled(bar, TOP_CORNERS, tokens.card);
                let stroke = egui::Stroke::new(1.0, tokens.border_strong);
                let inside = egui::StrokeKind::Inside;
                (ui.painter()).rect_stroke(card, theme::CARD_RADIUS, stroke, inside);
                let content = card.shrink(theme::GAP_SMALL);
                self.insets.push(content.with_min_y(below));
            }
            ui.add_space(card.left() - group.left());
        }
        // the first tab clears the rounded corner
        ui.add_space(theme::GAP_SMALL);
    }

    fn tab_bar_trailing_ui(
        &mut self,
        tiles: &egui_tiles::Tiles<View>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        _tabs: &egui_tiles::Tabs,
    ) {
        let top = tiles
            .rect(tile_id)
            .map_or(ui.max_rect().top(), |group| group.top());
        let row = egui::Rect::from_x_y_ranges(
            ui.cursor().min.x..=ui.clip_rect().right(),
            top..=top + TAB_BAR_HEIGHT,
        );
        // the button is centred in the bar
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let add = ui
            .scope_builder(egui::UiBuilder::new().max_rect(row).layout(layout), |ui| {
                // the + stands where the title of a next tab would start
                ui.add_space(theme::GAP_TIGHT);
                ui.spacing_mut().button_padding.x = theme::GAP_SMALL;
                // as high as the capitals of the titles, 9 points, so that it rounds to
                // the pixels as they do: at its full size it lies a pixel lower at scale 1
                let plus = egui::RichText::new(egui_phosphor::regular::PLUS).size(11.7);
                ui.add(theme::hover_frame(egui::Button::new(plus)))
                    .on_hover_text("Add a tab")
            })
            .inner;
        if add.clicked() {
            self.actions.push(Action::AddTab(tile_id));
        }
    }

    fn tab_bar_color(&self, _visuals: &egui::Visuals) -> egui::Color32 {
        // the bar is painted with rounded corners in `tab_bar_left_ui`; also the resting
        // resize line between the cards, so the gap shows the canvas
        egui::Color32::TRANSPARENT
    }

    fn tab_text_color(
        &self,
        visuals: &egui::Visuals,
        _tiles: &egui_tiles::Tiles<View>,
        _tile_id: TileId,
        state: &egui_tiles::TabState,
    ) -> egui::Color32 {
        if state.active {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        }
    }

    fn is_tile_draggable(&self, _tiles: &egui_tiles::Tiles<View>, tile_id: TileId) -> bool {
        // a view, by its title bar; a tab is dragged by `tab_ui`, and the empty part of a
        // tab bar, which would drag the group, drags nothing. Asked while egui_tiles has
        // the tile out of `tiles`, but every group has a name.
        !self.group_names.contains_key(&tile_id)
    }

    fn on_edit(&mut self, edit_action: egui_tiles::EditAction) {
        self.dropped |= edit_action == egui_tiles::EditAction::TileDropped;
        self.resized |= edit_action == egui_tiles::EditAction::TileResized;
    }

    fn paint_drag_preview(
        &self,
        visuals: &egui::Visuals,
        painter: &egui::Painter,
        parent_rect: Option<egui::Rect>,
        preview_rect: egui::Rect,
    ) {
        // where the drop lands, not the group it goes into; all of an empty group, which
        // the drop fills. Clipped where the parent is painted: a drop on a side of a
        // framed group wraps it and lands outside its frame.
        let stroke = theme::drop_stroke(visuals, 1.0);
        let fill = stroke.color.gamma_multiply(0.15);
        let rect = match self.filled {
            Some(filled) => inset(&self.insets, filled),
            None => {
                preview_rect.intersect(inset(&self.insets, parent_rect.unwrap_or(preview_rect)))
            }
        };
        painter.rect(
            rect,
            theme::CARD_RADIUS,
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
    }

    fn drag_ui(&mut self, _tiles: &egui_tiles::Tiles<View>, _ui: &mut egui::Ui, _tile_id: TileId) {
        // no title follows the pointer, the dragged one is veiled in its place
    }

    fn dragged_overlay_color(&self, _visuals: &egui::Visuals) -> egui::Color32 {
        // veiled in `paint_on_top_of_tile`, with the corners of its card
        egui::Color32::TRANSPARENT
    }

    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        SIMPLIFY
    }
}

/// Where the tile laid out at `rect` is painted: inside the innermost of `insets` it lies
/// in, see [`Behavior::insets`], as egui_tiles lays out what a tab holds at the full
/// width of its group.
fn inset(insets: &[egui::Rect], rect: egui::Rect) -> egui::Rect {
    (insets.iter().rev())
        .find(|inset| inset.intersects(rect) && rect.top() >= inset.top())
        .map_or(rect, |inset| rect.intersect(*inset))
}

#[cfg(test)]
mod tests;
