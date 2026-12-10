use super::*;
use crate::store::MemoryStore;
use crate::widgets::time::TimeRange;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::cell::RefCell;
use std::rc::Rc;

fn children(layout: &Layout, tile_id: TileId) -> Vec<TileId> {
    layout.container(tile_id).unwrap().children_vec()
}

fn kind(layout: &Layout, tile_id: TileId) -> GroupKind {
    GroupKind::of(layout.container(tile_id).unwrap())
}

/// The view or group that holds the whole of `layout`.
pub(super) fn root(layout: &Layout) -> TileId {
    layout.tree.root().expect("the layout is not empty")
}

/// Adds a tab at the end of the group of tabs that holds the whole of `layout`.
fn add_tab(layout: &mut Layout) -> TileId {
    let root = root(layout);
    layout.add_tab_to(root)
}

/// A layout with a tab holding a plot and a log view, and their ids.
fn default_layout() -> (Layout, TileId, TileId, TileId) {
    let layout = Layout::with_plot_and_logs();
    let tab = children(&layout, root(&layout))[0];
    let views = children(&layout, tab);
    (layout, tab, views[0], views[1])
}

/// The layout `nested()` builds and the ids of its groups and views, by their names in
/// the fixture: groups three levels below the top level, tabs and empty ones among them.
pub(super) struct Nested {
    pub layout: Layout,
    pub tab: TileId,
    pub xy: TileId,
    pub tabs2: TileId,
    pub plot_tab: TileId,
    pub plot: TileId,
    pub page: TileId,
    pub logs: TileId,
    pub row: TileId,
    pub table: TileId,
    pub tabs3: TileId,
    pub states_tab: TileId,
    pub states: TileId,
    pub empty: TileId,
}

fn view_node(view_type: ViewType, name: &str) -> file::Node {
    file::Node::View(View::new(view_type, name.to_owned()))
}

fn group_node(
    name: &str,
    kind: GroupKind,
    active: Option<usize>,
    children: Vec<file::Node>,
) -> file::Node {
    file::Node::Group(Group {
        name: name.to_owned(),
        kind,
        children,
        shares: vec![],
        active,
    })
}

/// A tab named "`name` tab" that holds the view `name` of `view_type`.
fn tab_node(view_type: ViewType, name: &str) -> file::Node {
    let tab = format!("{name} tab");
    group_node(
        &tab,
        GroupKind::Vertical,
        None,
        vec![view_node(view_type, name)],
    )
}

/// The tile of `layout` named `name`.
pub(super) fn named(layout: &Layout, name: &str) -> TileId {
    layout
        .tree
        .tiles
        .tile_ids()
        .find(|&id| layout.name(id) == name)
        .unwrap_or_else(|| panic!("no tile named {name}"))
}

/// The open tab of the group of tabs `group`.
fn active(layout: &Layout, group: TileId) -> Option<TileId> {
    match layout.container(group) {
        Some(Container::Tabs(tabs)) => tabs.active,
        _ => panic!("{group:?} is no group of tabs"),
    }
}

/// The names of the children of `group`.
fn names(layout: &Layout, group: TileId) -> Vec<String> {
    (children(layout, group).into_iter())
        .map(|id| layout.name(id).to_owned())
        .collect()
}

/// Asserts that no view is a tab, at any depth: every child of a group of tabs is a
/// group.
fn assert_tabs_are_groups(layout: &Layout, case: &str) {
    for (_, tile) in layout.tree.tiles.iter() {
        if let Tile::Container(Container::Tabs(tabs)) = tile {
            for &tab in &tabs.children {
                let name = layout.name(tab);
                assert!(layout.view(tab).is_none(), "{case}: {name} is a tab");
            }
        }
    }
}

/// Asserts that `tab` is a group named after the view `view` that holds just it.
pub(super) fn assert_tab_of(layout: &Layout, tab: TileId, view: TileId) {
    assert_eq!(children(layout, tab), [view]);
    assert_eq!(layout.name(tab), layout.name(view));
}

/// Asserts that `group` shows two tabs, of `first` and of `second`, see [`assert_tab_of`],
/// the second open.
fn assert_two_tabs(layout: &Layout, group: TileId, first: TileId, second: TileId) {
    assert_eq!(kind(layout, group), GroupKind::Tabs);
    let tabs = children(layout, group);
    assert_eq!(tabs.len(), 2);
    assert_tab_of(layout, tabs[0], first);
    assert_tab_of(layout, tabs[1], second);
    assert_eq!(active(layout, group), Some(tabs[1]));
}

/// The saved form of `nested()`, see there.
fn nested_saved() -> Option<file::Node> {
    use GroupKind::{Horizontal, Tabs, Vertical};
    let tab = group_node(
        "Tab 1",
        Vertical,
        None,
        vec![
            view_node(ViewType::Plot, "XY 1"),
            group_node(
                "Group 1",
                Tabs,
                Some(0),
                vec![
                    tab_node(ViewType::Plot, "Plot 1"),
                    group_node(
                        "Tab 2",
                        Vertical,
                        None,
                        vec![view_node(ViewType::Logs, "Logs 1")],
                    ),
                ],
            ),
            group_node(
                "Group 2",
                Horizontal,
                None,
                vec![
                    view_node(ViewType::Table, "Table 1"),
                    group_node(
                        "Group 3",
                        Tabs,
                        Some(0),
                        vec![
                            tab_node(ViewType::States, "States 1"),
                            group_node("Tab 3", Vertical, None, vec![]),
                        ],
                    ),
                ],
            ),
        ],
    );
    Some(group_node("", GroupKind::Tabs, Some(0), vec![tab]))
}

/// A layout with groups at every depth, to test the tree operations on:
///
/// ```text
/// root       Tabs, open: tab                                      depth 0
/// tab        "Tab 1"   Vertical [xy, tabs2, row]                  1
/// xy         "XY 1"    view                                       2
/// tabs2      "Group 1" Tabs [plot_tab, page], open: plot_tab      2
/// plot_tab   "Plot 1 tab" Vertical [plot], a tab                  3
/// plot       "Plot 1"  view                                       4
/// page       "Tab 2"   Vertical [logs], a tab                     3
/// logs       "Logs 1"  view                                       4
/// row        "Group 2" Horizontal [table, tabs3]                  2
/// table      "Table 1" view                                       3
/// tabs3      "Group 3" Tabs [states_tab, empty], open: states_tab 3
/// states_tab "States 1 tab" Vertical [states], a tab              4
/// states     "States 1" view                                      5
/// empty      "Tab 3"   Vertical [], an empty tab                  4
/// ```
pub(super) fn nested() -> Nested {
    let layout = Layout::from_saved(nested_saved());
    Nested {
        tab: named(&layout, "Tab 1"),
        xy: named(&layout, "XY 1"),
        tabs2: named(&layout, "Group 1"),
        plot_tab: named(&layout, "Plot 1 tab"),
        plot: named(&layout, "Plot 1"),
        page: named(&layout, "Tab 2"),
        logs: named(&layout, "Logs 1"),
        row: named(&layout, "Group 2"),
        table: named(&layout, "Table 1"),
        tabs3: named(&layout, "Group 3"),
        states_tab: named(&layout, "States 1 tab"),
        states: named(&layout, "States 1"),
        empty: named(&layout, "Tab 3"),
        layout,
    }
}

#[test]
fn the_default_layout_is_empty() {
    let layout = Layout::default();
    assert!(layout.tree.is_empty());
    assert!(layout.to_saved().is_none());
    assert_eq!(layout.selected, None);
}

#[test]
fn a_view_added_at_a_side_across_the_group_is_grouped_with_the_view() {
    let (mut layout, tab, plot, logs) = default_layout();
    let table = layout.add_view_beside(plot, Side::Right, ViewType::Table);
    let group = children(&layout, tab)[0];
    assert_eq!(children(&layout, tab), [group, logs]);
    assert_eq!(kind(&layout, group), GroupKind::Horizontal);
    assert_eq!(children(&layout, group), [plot, table]);
    assert_eq!(layout.view(table).unwrap().view_type(), ViewType::Table);
    assert_eq!(layout.selected, Some(table));
}

#[test]
fn a_view_added_at_a_side_along_the_group_goes_next_to_the_view() {
    let (mut layout, tab, plot, logs) = default_layout();
    let states = layout.add_view_beside(plot, Side::Bottom, ViewType::States);
    assert_eq!(children(&layout, tab), [plot, states, logs]);
    assert_eq!(layout.name(states), "States 1");
}

#[test]
fn dropping_before_and_after_reorders() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.drop_tile(logs, plot, Drop::Before);
    assert_eq!(children(&layout, tab), [logs, plot]);
    layout.drop_tile(logs, plot, Drop::After);
    assert_eq!(children(&layout, tab), [plot, logs]);
}

#[test]
fn dropping_at_a_side_along_the_group_reorders() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.drop_tile(logs, plot, Drop::Side(Side::Top));
    assert_eq!(children(&layout, tab), [logs, plot]);
    layout.drop_tile(logs, plot, Drop::Side(Side::Bottom));
    assert_eq!(children(&layout, tab), [plot, logs]);
}

#[test]
fn dropping_at_a_side_across_a_group_of_just_the_two_turns_the_group() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.drop_tile(logs, plot, Drop::Side(Side::Left));
    assert_eq!(children(&layout, root(&layout)), [tab]);
    assert_eq!(kind(&layout, tab), GroupKind::Horizontal);
    assert_eq!(children(&layout, tab), [logs, plot]);
}

#[test]
fn dropping_at_a_side_across_the_group_groups_in_that_direction() {
    let (mut layout, tab, plot, logs) = default_layout();
    let states = layout.add_view_into(tab, ViewType::States);
    layout.drop_tile(logs, plot, Drop::Side(Side::Left));
    let group = children(&layout, tab)[0];
    assert_eq!(children(&layout, tab), [group, states]);
    assert_eq!(kind(&layout, group), GroupKind::Horizontal);
    assert_eq!(children(&layout, group), [logs, plot]);
    assert_eq!(layout.name(group), "Group 1");

    // the side decides the direction, not the level
    let table = layout.add_view_into(group, ViewType::Table);
    layout.drop_tile(table, logs, Drop::Side(Side::Left));
    assert_eq!(children(&layout, group), [table, logs, plot]);
    layout.drop_tile(table, plot, Drop::Side(Side::Bottom));
    let inner = children(&layout, group)[1];
    assert_eq!(children(&layout, group), [logs, inner]);
    assert_eq!(kind(&layout, inner), GroupKind::Vertical);
    assert_eq!(children(&layout, inner), [plot, table]);
}

#[test]
fn moving_the_last_view_out_of_a_group_removes_the_group() {
    let (mut layout, tab, plot, logs) = default_layout();
    let new_tab = add_tab(&mut layout);
    layout.drop_tile(plot, new_tab, Drop::Into);
    layout.drop_tile(logs, new_tab, Drop::Into);
    assert_eq!(children(&layout, root(&layout)), [new_tab]);
    assert!(layout.tree.tiles.get(tab).is_none());
}

#[test]
fn deleting_the_last_view_of_the_layout_leaves_the_empty_layout() {
    // in the last tab of the outermost group of tabs
    let (mut layout, tab, plot, logs) = default_layout();
    let tabs = root(&layout);
    layout.delete(plot);
    layout.delete(logs);
    assert!(layout.tree.is_empty());
    layout.undo_delete();
    assert_eq!(root(&layout), tabs);
    assert_eq!(children(&layout, tabs), [tab]);
    assert_eq!(children(&layout, tab), [logs]);

    // a view that is the whole layout
    let mut layout = Layout::default();
    layout.add_view(ViewType::Plot);
    let plot = root(&layout);
    layout.delete(plot);
    assert!(layout.tree.is_empty());
    layout.undo_delete();
    assert_eq!(root(&layout), plot);
}

#[test]
fn a_group_cannot_be_dropped_into_itself() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.drop_tile(tab, plot, Drop::Side(Side::Left));
    layout.drop_tile(tab, tab, Drop::Into);
    assert_eq!(children(&layout, root(&layout)), [tab]);
    assert_eq!(children(&layout, tab), [plot, logs]);
}

#[test]
fn double_clicking_a_tab_renames_it_and_a_click_only_selects_it() {
    let mut layout = Layout::with_plot_and_logs();
    let main = children(&layout, root(&layout))[0];
    add_tab(&mut layout);
    let renaming = Rc::new(RefCell::new(None));
    let renamed = renaming.clone();
    let selection = Rc::new(RefCell::new(None));
    let selected = selection.clone();
    let model = MemoryStore::default();
    let mut time = TimeRange::default();
    let mut invoker = crate::store::actions::Invoker::default();
    // a step for each event of a click, short enough for two clicks to make a double
    // click
    let mut harness = Harness::builder()
        .with_context_setup(crate::widgets::theme::install)
        .with_step_dt(0.04)
        .build_ui(move |ui| {
            let mut context = ViewContext {
                store: &model,
                time: &mut time,
                invoker: &mut invoker,
                formats: &crate::widgets::view::NO_FORMATS,
                titled: false,
                plots: &crate::widgets::view::NO_PLOTS,
            };
            layout.ui(ui, &mut context);
            *renamed.borrow_mut() = layout.renaming.as_ref().map(|renaming| renaming.tile_id);
            *selected.borrow_mut() = layout.selected;
        });
    // a second, so that the next click is a click of its own
    let wait = |harness: &mut Harness<'_>| {
        for _ in 0..25 {
            harness.step();
        }
    };
    harness.run();

    // the first click opens the tab, the second selects it
    harness.get_by_label("Tab 1").click();
    wait(&mut harness);
    assert_eq!(*renaming.borrow(), None);
    harness.get_by_label("Tab 1").click();
    wait(&mut harness);
    assert_eq!(*renaming.borrow(), None);
    assert_eq!(*selection.borrow(), Some(main));
    harness.get_by_label("Tab 1").click();
    harness.get_by_label("Tab 1").click();
    harness.run();
    assert_eq!(*renaming.borrow(), Some(main));
}

/// A harness showing `layout` in the center pane.
fn center_harness(layout: Rc<RefCell<Layout>>) -> Harness<'static> {
    center_harness_with(
        layout,
        Harness::builder()
            .with_context_setup(crate::widgets::theme::install)
            .with_size(egui::vec2(800.0, 600.0)),
    )
}

/// A harness of `builder` showing `layout` in the center pane.
fn center_harness_with(
    layout: Rc<RefCell<Layout>>,
    builder: egui_kittest::HarnessBuilder,
) -> Harness<'static> {
    center_harness_in(layout, builder, None)
}

/// A harness of `builder` showing `layout` in the center pane, in the top left corner of
/// `shown` size if given, so that menus have the rest of the screen.
fn center_harness_in(
    layout: Rc<RefCell<Layout>>,
    builder: egui_kittest::HarnessBuilder,
    shown: Option<egui::Vec2>,
) -> Harness<'static> {
    let model = MemoryStore::default();
    let mut time = TimeRange::default();
    let mut invoker = crate::store::actions::Invoker::default();
    builder.build_ui(move |ui| {
        let mut context = ViewContext {
            store: &model,
            time: &mut time,
            invoker: &mut invoker,
            formats: &crate::widgets::view::NO_FORMATS,
            titled: false,
            plots: &crate::widgets::view::NO_PLOTS,
        };
        match shown {
            None => layout.borrow_mut().ui(ui, &mut context),
            Some(size) => {
                let rect = egui::Rect::from_min_size(ui.max_rect().min, size);
                let builder = egui::UiBuilder::new().max_rect(rect);
                ui.scope_builder(builder, |ui| {
                    ui.set_clip_rect(rect);
                    layout.borrow_mut().ui(ui, &mut context);
                });
            }
        }
    })
}

#[test]
fn dragging_a_view_by_its_title_to_the_side_of_another_moves_it_there() {
    let (layout, tab, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();

    let title = harness.get_by_label("Plot 1").rect().center();
    let logs_title = harness.get_by_label("Logs 1").rect().center();
    // the right side of the log view, below its title
    let target = egui::pos2(780.0, logs_title.y + 80.0);
    harness.drag_at(title);
    harness.run();
    harness.hover_at(title + egui::vec2(40.0, 40.0));
    harness.run();
    harness.hover_at(target);
    harness.run();
    harness.drop_at(target);
    harness.run();

    // the tab held just the two views, so it turns
    let layout = layout.borrow();
    assert_eq!(kind(&layout, tab), GroupKind::Horizontal);
    assert_eq!(children(&layout, tab), [logs, plot]);
    assert_eq!(layout.selected, Some(plot));
}

/// The shares of the first group of the top level of `layout`, as it is saved.
fn saved_shares(layout: &Layout) -> Vec<f32> {
    match &saved_group(layout).children[0] {
        file::Node::Group(group) => group.shares.clone(),
        file::Node::View(_) => panic!("the first child is no group"),
    }
}

#[test]
fn dragging_the_line_between_two_views_resizes_them_and_is_saved() {
    let (layout, _, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let rects = || {
        let tiles = &layout.borrow().tree.tiles;
        (tiles.rect(plot).unwrap(), tiles.rect(logs).unwrap())
    };
    let (top, bottom) = rects();
    assert_eq!(saved_shares(&layout.borrow()), [1.0, 1.0]);

    let line = egui::pos2(top.center().x, (top.bottom() + bottom.top()) / 2.0);
    let to = line + egui::vec2(0.0, 100.0);
    harness.drag_at(line);
    harness.run();
    harness.hover_at(line + egui::vec2(0.0, 50.0));
    harness.run();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();

    let (top_after, bottom_after) = rects();
    assert!(
        (top_after.height() - top.height() - 100.0).abs() < 2.0,
        "{top_after:?}"
    );
    assert!((bottom.height() - bottom_after.height() - 100.0).abs() < 2.0);
    let shares = saved_shares(&layout.borrow());
    let ratio = top_after.height() / bottom_after.height();
    assert!((shares[0] / shares[1] - ratio).abs() < 0.05, "{shares:?}");
    let (loaded, _) = through_json(&layout.borrow());
    assert_eq!(saved_shares(&loaded), shares);
}

#[test]
fn dragging_a_tab_onto_another_tab_reorders_the_tabs() {
    let (mut layout, tab, _, _) = default_layout();
    let second = add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();

    let from = harness.get_by_label("Tab 2").rect().center();
    let to = harness.get_by_label("Tab 1").rect().left_center() + egui::vec2(4.0, 0.0);
    harness.drag_at(from);
    harness.run();
    harness.hover_at(from + egui::vec2(-20.0, 0.0));
    harness.run();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();

    let layout = layout.borrow();
    assert_eq!(children(&layout, root(&layout)), [second, tab]);
}

#[test]
fn the_plus_after_the_tabs_adds_a_tab_and_opens_it() {
    let (layout, tab, _, _) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label(egui_phosphor::regular::PLUS).click();
    harness.run();

    let layout = layout.borrow();
    let tabs = children(&layout, root(&layout));
    assert_eq!(tabs.len(), 2);
    assert_eq!(tabs[0], tab);
    assert_eq!(layout.name(tabs[1]), "Tab 2");
    assert_eq!(layout.selected, Some(tabs[1]));
}

#[test]
fn a_view_type_clicked_in_an_empty_tab_is_added_to_it() {
    let (mut layout, _, _, _) = default_layout();
    let tab = add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Heatmap").click();
    harness.run();

    let layout = layout.borrow();
    let views = children(&layout, tab);
    assert_eq!(views.len(), 1);
    assert_eq!(
        layout.view(views[0]).unwrap().view_type(),
        ViewType::Heatmap
    );
    assert_eq!(layout.selected, Some(views[0]));
}

#[test]
fn a_view_type_clicked_in_the_empty_layout_is_the_whole_layout() {
    let layout = Rc::new(RefCell::new(Layout::default()));
    let mut harness = center_harness(layout.clone());
    harness.run();
    assert!(
        harness
            .query_by_label(egui_phosphor::regular::PLUS)
            .is_none()
    );
    harness.get_by_label("Plot").click();
    harness.run();

    let view = root(&layout.borrow());
    assert_eq!(layout.borrow().name(view), "Plot 1");
    let card = rect_of(&layout, view);
    let bar = card.with_max_y(card.top() + TITLE_BAR_HEIGHT);
    assert!(bar.contains_rect(harness.get_by_label("Plot 1").rect()));
    assert!(
        harness
            .query_by_label(egui_phosphor::regular::PLUS)
            .is_none()
    );
}

#[test]
fn the_menu_of_a_title_adds_a_view_below() {
    let (layout, tab, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Plot 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Add below").hover();
    harness.run();
    harness.get_by_label_contains("XY").click();
    harness.run();

    let layout = layout.borrow();
    let views = children(&layout, tab);
    assert_eq!(views.len(), 3);
    assert_eq!((views[0], views[2]), (plot, logs));
    assert_eq!(layout.view(views[1]).unwrap().view_type(), ViewType::Xy);
}

#[test]
fn deleting_a_view_while_renaming_it_ends_the_renaming() {
    let (mut layout, _, plot, _) = default_layout();
    layout.start_rename(plot);
    layout.remove(plot);
    assert!(layout.renaming.is_none());
}

#[test]
fn the_menu_of_a_title_deletes_the_view() {
    let (layout, tab, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Logs 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Delete").click();
    harness.run();

    let layout = layout.borrow();
    assert_eq!(children(&layout, tab), [plot]);
    assert!(layout.view(logs).is_none());
}

#[test]
fn the_menu_of_a_tab_deletes_the_tab_with_its_views() {
    let (mut layout, tab, plot, _) = default_layout();
    let second = add_tab(&mut layout);
    layout.add_view_into(second, ViewType::Table);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Tab 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Delete").click();
    harness.run();

    let layout = layout.borrow();
    assert_eq!(children(&layout, root(&layout)), [second]);
    assert!(layout.tree.tiles.get(tab).is_none());
    assert!(layout.view(plot).is_none());
}

#[test]
fn the_menu_of_a_tab_renames_it() {
    let (layout, tab, _, _) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Tab 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Rename").click();
    harness.run();

    let layout = layout.borrow();
    assert_eq!(
        layout.renaming.as_ref().map(|renaming| renaming.tile_id),
        Some(tab)
    );
}

#[test]
fn switching_tabs_keeps_the_selected_view_and_the_open_tab_is_selected_by_a_click() {
    let (mut layout, tab, plot, _) = default_layout();
    let second = add_tab(&mut layout);
    layout.add_view_into(second, ViewType::Table);
    layout.select(plot);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();

    harness.get_by_label("Tab 2").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(plot));
    harness.get_by_label("Tab 1").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(plot));
    harness.get_by_label("Tab 1").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(tab));
}

/// The number of groups shown as tabs in `layout`.
fn tab_groups(layout: &Layout) -> usize {
    (layout.tree.tiles.iter())
        .filter(|(_, tile)| matches!(tile, Tile::Container(Container::Tabs(_))))
        .count()
}

/// A layout of the saved `node` with nothing selected.
fn layout_of(node: file::Node) -> Layout {
    Layout::from_saved(Some(node))
}

#[test]
fn a_view_from_the_menu_bar_goes_by_the_selection_and_makes_no_tabs() {
    // into the empty layout: the view is the layout
    let mut layout = Layout::default();
    layout.add_view(ViewType::Table);
    let table = root(&layout);
    assert_eq!(layout.name(table), "Table 1");
    assert_eq!(layout.selected, Some(table));

    let added = |layout: &mut Layout, selected: Option<TileId>| {
        let tabs = tab_groups(layout);
        layout.selected = selected;
        layout.add_view(ViewType::Table);
        assert_eq!(tab_groups(layout), tabs);
        // the new view is selected
        let table = layout.selected.unwrap();
        assert_eq!(layout.view(table).unwrap().view_type(), ViewType::Table);
        table
    };
    // into a selected tab, and into a selected group of tabs in a tab of its own
    let (mut layout, tab, plot, logs) = default_layout();
    let table = added(&mut layout, Some(tab));
    assert_eq!(children(&layout, tab), [plot, logs, table]);
    let (mut layout, tab, _, _) = default_layout();
    let tabs = root(&layout);
    let table = added(&mut layout, Some(tabs));
    let new = children(&layout, tabs)[1];
    assert_eq!(children(&layout, tabs), [tab, new]);
    assert_tab_of(&layout, new, table);

    // at the right of a selected view, across its group or along it
    let (mut layout, tab, plot, logs) = default_layout();
    let table = added(&mut layout, Some(plot));
    let group = children(&layout, tab)[0];
    assert_eq!(children(&layout, tab), [group, logs]);
    assert_eq!(kind(&layout, group), GroupKind::Horizontal);
    assert_eq!(children(&layout, group), [plot, table]);
    let mut n = nested();
    let new = added(&mut n.layout, Some(n.table));
    assert_eq!(children(&n.layout, n.row), [n.table, new, n.tabs3]);

    // with nothing selected, at the right of the whole layout
    let views = || {
        vec![
            view_node(ViewType::Plot, "Plot 1"),
            view_node(ViewType::Logs, "Logs 1"),
        ]
    };
    let wholes = [
        view_node(ViewType::Plot, "Plot 1"),
        group_node("Rows", GroupKind::Vertical, None, views()),
        group_node(
            "Pages",
            GroupKind::Tabs,
            Some(0),
            vec![tab_node(ViewType::Plot, "Plot 1")],
        ),
    ];
    for whole in wholes {
        let mut layout = layout_of(whole);
        let before = root(&layout);
        let table = added(&mut layout, None);
        let after = root(&layout);
        assert_eq!(kind(&layout, after), GroupKind::Horizontal);
        assert_eq!(children(&layout, after), [before, table]);
    }
}

#[test]
fn the_menu_button_of_a_title_opens_its_menu() {
    let (layout, tab, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let buttons: Vec<_> = harness
        .get_all_by_label(egui_phosphor::regular::DOTS_THREE)
        .collect();
    assert_eq!(buttons.len(), 2);
    buttons[1].click();
    harness.run();
    harness.get_by_label_contains("Delete").click();
    harness.run();

    let layout = layout.borrow();
    assert_eq!(children(&layout, tab), [plot]);
    assert!(layout.view(logs).is_none());
}

#[test]
fn clicking_a_title_renames_the_view_without_moving_it() {
    let (layout, tab, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Plot 1").click();
    harness.run();
    let layout = layout.borrow();
    assert_eq!(children(&layout, tab), [plot, logs]);
    assert_eq!(
        layout.renaming.as_ref().map(|renaming| renaming.tile_id),
        Some(plot)
    );
}

#[test]
fn removing_a_group_removes_its_views() {
    let (mut layout, tab, plot, _) = default_layout();
    layout.remove(tab);
    assert!(layout.tree.is_empty());
    assert!(layout.view(plot).is_none());
}

/// The distribution at `tile_id` of `layout`.
fn distribution(
    layout: &mut Layout,
    tile_id: TileId,
) -> &mut crate::widgets::view::distribution::Distribution {
    match layout.tree.tiles.get_mut(tile_id) {
        Some(Tile::Pane(View {
            kind: ViewKind::Distribution(distribution),
            ..
        })) => distribution,
        _ => panic!("{tile_id:?} is no distribution"),
    }
}

/// The plot at `tile_id` of `layout`.
fn plot(layout: &mut Layout, tile_id: TileId) -> &mut crate::widgets::view::plot::Plot {
    match layout.tree.tiles.get_mut(tile_id) {
        Some(Tile::Pane(View {
            kind: ViewKind::Plot(plot),
            ..
        })) => plot,
        _ => panic!("{tile_id:?} is no plot"),
    }
}

#[test]
fn the_plots_of_the_layout_are_listed_with_the_y_ranges_they_show() {
    let (mut layout, tab, first, _) = default_layout();
    let distribution = layout.add_view_into(tab, ViewType::Distribution);
    layout.add_view_into(tab, ViewType::Plot);
    let model = MemoryStore::default();
    let names =
        |plots: &Plots| -> Vec<String> { plots.0.iter().map(|plot| plot.name.clone()).collect() };
    // only plots, in the order of the layout
    let plots = layout.plots(&model);
    assert_eq!(names(&plots), ["Plot 1", "Plot 2"]);
    assert_eq!(plots.0[0].id, view_id(first));
    assert!(plots.get(view_id(distribution)).is_none());
    assert_eq!(plots.0[0].y_range, None);
    // fixed, then zoomed or panned
    (
        plot(&mut layout, first).y_min,
        plot(&mut layout, first).y_max,
    ) = (Some(-1.0), Some(4.0));
    assert_eq!(layout.plots(&model).0[0].y_range, Some((-1.0, 4.0)));
    plot(&mut layout, first).y_view = Some((0.5, 2.0));
    assert_eq!(layout.plots(&model).0[0].y_range, Some((0.5, 2.0)));
}

#[test]
fn deleting_a_plot_drops_the_links_to_it() {
    let (mut layout, tab, plot, logs) = default_layout();
    let shown = layout.add_view_into(tab, ViewType::Distribution);
    distribution(&mut layout, shown).link = Some(view_id(plot));
    layout.remove(logs);
    assert_eq!(distribution(&mut layout, shown).link, Some(view_id(plot)));
    layout.remove(plot);
    assert_eq!(distribution(&mut layout, shown).link, None);
}

#[test]
fn a_linked_histogram_takes_the_traces_of_the_plot() {
    let (mut layout, tab, source, logs) = default_layout();
    let shown = layout.add_view_into(tab, ViewType::Distribution);
    let view = |layout: &mut Layout, tile_id| match layout.tree.tiles.get_mut(tile_id) {
        Some(Tile::Pane(view)) => view.clone(),
        _ => panic!("{tile_id:?} is no view"),
    };
    distribution(&mut layout, shown).traces = ["own".to_owned()].into();
    let traces: std::collections::BTreeSet<String> = ["a".to_owned(), "b".to_owned()].into();
    plot(&mut layout, source).traces = traces.clone();
    if let Some(Tile::Pane(view)) = layout.tree.tiles.get_mut(source) {
        view.wildcards.insert("motor".to_owned());
        view.formats
            .set("a", crate::store::numbers::DisplayFormat::Hex);
    }
    // unlinked, it keeps its own
    layout.take_linked_traces();
    assert_eq!(
        distribution(&mut layout, shown).traces,
        ["own".to_owned()].into()
    );
    layout.select(shown);
    assert_eq!(layout.selected_link(), None);

    distribution(&mut layout, shown).link = Some(view_id(source));
    layout.take_linked_traces();
    let linked = view(&mut layout, shown);
    assert_eq!(distribution(&mut layout, shown).traces, traces);
    assert_eq!(linked.wildcards, ["motor".to_owned()].into());
    assert_eq!(
        linked.formats.of("a"),
        crate::store::numbers::DisplayFormat::Hex
    );
    assert_eq!(layout.selected_link(), Some("Plot 1"));
    // as the plot changes
    plot(&mut layout, source).traces.remove("b");
    layout.take_linked_traces();
    assert_eq!(
        distribution(&mut layout, shown).traces,
        ["a".to_owned()].into()
    );
    // a link to another view takes nothing
    distribution(&mut layout, shown).link = Some(view_id(logs));
    distribution(&mut layout, shown).traces.clear();
    layout.take_linked_traces();
    assert!(distribution(&mut layout, shown).traces.is_empty());
    assert_eq!(layout.selected_link(), None);
    // unlinked, it keeps what it took
    distribution(&mut layout, shown).link = Some(view_id(source));
    layout.take_linked_traces();
    distribution(&mut layout, shown).link = None;
    plot(&mut layout, source).traces.clear();
    layout.take_linked_traces();
    assert_eq!(
        distribution(&mut layout, shown).traces,
        ["a".to_owned()].into()
    );
}

#[test]
fn links_between_views_survive_saving_and_loading() {
    let (mut layout, tab, first, _) = default_layout();
    let second = layout.add_view_into(tab, ViewType::Plot);
    let shown = layout.add_view_into(tab, ViewType::Distribution);
    // the tiles no longer count from the first
    layout.remove(first);
    distribution(&mut layout, shown).link = Some(view_id(second));
    let saved = layout.to_saved();
    let json = serde_json::to_string(&saved).unwrap();
    // the plot is the second view saved, after the logs
    assert!(json.contains(r#""link":1"#), "{json}");

    let mut loaded = Layout::from_saved(serde_json::from_str(&json).unwrap());
    let tab = children(&loaded, root(&loaded))[0];
    let [_, plot, shown] = children(&loaded, tab)[..] else {
        panic!("three views");
    };
    assert_eq!(loaded.view(plot).unwrap().name, "Plot 2");
    assert_eq!(distribution(&mut loaded, shown).link, Some(view_id(plot)));
    assert_eq!(serde_json::to_string(&loaded.to_saved()).unwrap(), json);
}

#[test]
fn a_deleted_view_comes_back_by_undo_with_its_links() {
    let (mut layout, tab, plot, logs) = default_layout();
    let shown = layout.add_view_into(tab, ViewType::Distribution);
    distribution(&mut layout, shown).link = Some(view_id(plot));
    assert!(!layout.can_undo_delete());

    layout.select(plot);
    layout.delete_selected();
    assert_eq!(children(&layout, tab), [logs, shown]);
    assert_eq!(distribution(&mut layout, shown).link, None);
    assert!(layout.can_undo_delete());
    // the app is told once
    assert_eq!(layout.take_deleted().as_deref(), Some("Plot 1"));
    assert_eq!(layout.take_deleted(), None);

    layout.undo_delete();
    assert_eq!(children(&layout, tab), [plot, logs, shown]);
    assert_eq!(distribution(&mut layout, shown).link, Some(view_id(plot)));
    assert_eq!(layout.selected, Some(plot));
    assert!(!layout.can_undo_delete());
}

#[test]
fn a_deleted_tab_comes_back_by_undo_and_opens() {
    let (mut layout, tab, plot, logs) = default_layout();
    let second = add_tab(&mut layout);
    layout.add_view_into(second, ViewType::Table);
    layout.delete(tab);
    assert_eq!(layout.take_deleted().as_deref(), Some("Tab 1"));
    assert_eq!(children(&layout, root(&layout)), [second]);

    layout.undo_delete();
    assert_eq!(children(&layout, root(&layout)), [tab, second]);
    assert_eq!(children(&layout, tab), [plot, logs]);
    assert_eq!(layout.selected, Some(tab));
    assert!(layout.tree.active_tiles().contains(&plot));
}

#[test]
fn undo_brings_back_the_layout_before_the_last_delete() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.delete(plot);
    layout.delete(logs);
    layout.undo_delete();
    assert_eq!(children(&layout, tab), [logs]);
    assert!(!layout.can_undo_delete());
}

#[test]
fn changing_the_layout_after_a_delete_forgets_the_undo() {
    let changes: [fn(&mut Layout, TileId); 4] = [
        |layout, _| layout.add_view(ViewType::Table),
        |layout, _| {
            add_tab(layout);
        },
        |layout, tab| layout.set_group_kind(tab, GroupKind::Horizontal),
        |layout, tab| layout.set_name(tab, "Main".to_owned()),
    ];
    for change in changes {
        let (mut layout, tab, plot, _) = default_layout();
        layout.delete(plot);
        change(&mut layout, tab);
        assert!(!layout.can_undo_delete());
        layout.undo_delete();
        assert!(layout.view(plot).is_none());
    }
}

#[test]
fn clearing_the_layout_can_be_undone() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.select(logs);
    layout.clear();
    assert!(layout.tree.is_empty());
    assert_eq!(layout.selected, None);
    assert_eq!(layout.take_deleted().as_deref(), Some("all views"));

    layout.undo_delete();
    assert_eq!(children(&layout, root(&layout)), [tab]);
    assert_eq!(children(&layout, tab), [plot, logs]);
    assert_eq!(layout.selected, Some(logs));
}

#[test]
fn clearing_an_empty_layout_keeps_the_undo_of_the_last_delete() {
    let (mut layout, tab, _, _) = default_layout();
    layout.delete(tab);
    layout.take_deleted();
    layout.clear();
    assert_eq!(layout.take_deleted(), None);
    layout.undo_delete();
    assert_eq!(children(&layout, root(&layout)), [tab]);
}

#[test]
fn deleting_without_a_selection_does_nothing() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.selected = None;
    layout.delete_selected();
    assert_eq!(children(&layout, tab), [plot, logs]);
    assert!(!layout.can_undo_delete());
    assert_eq!(layout.take_deleted(), None);
}

#[test]
fn renaming_the_selected_view_opens_its_tab() {
    let (mut layout, _, plot, _) = default_layout();
    let second = add_tab(&mut layout);
    layout.add_view_into(second, ViewType::Table);
    layout.selected = Some(plot);
    layout.rename_selected();
    assert_eq!(
        layout.renaming.as_ref().map(|renaming| renaming.tile_id),
        Some(plot)
    );
    assert!(layout.tree.active_tiles().contains(&plot));
}

#[test]
fn the_cross_on_a_hovered_tab_deletes_it() {
    let (mut layout, tab, _, _) = default_layout();
    let second = add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    // only the tab under the pointer shows it
    assert!(harness.query_by_label(egui_phosphor::regular::X).is_none());
    harness.get_by_label("Tab 1").hover();
    harness.run();
    harness.get_by_label(egui_phosphor::regular::X).click();
    harness.run();

    let mut layout = layout.borrow_mut();
    assert_eq!(children(&layout, root(&layout)), [second]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Tab 1"));
    layout.undo_delete();
    assert_eq!(children(&layout, root(&layout)), [tab, second]);
}

#[test]
fn a_tab_tells_how_to_rename_and_move_it() {
    let (layout, _, _, _) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout);
    harness.run();
    harness.get_by_label("Tab 1").hover();
    harness.run();
    harness.get_by_label("Double-click to rename, drag to move, right-click for more");
}

#[test]
fn each_delete_has_its_own_undo_number() {
    let mut layout = Layout::with_plot_and_logs();
    assert_eq!(layout.undo_number(), None);
    layout.select_view_showing_traces();
    layout.delete(layout.selected.unwrap());
    let first = layout.undo_number().unwrap();
    layout.clear();
    let second = layout.undo_number().unwrap();
    assert_ne!(first, second);
    layout.undo_delete();
    assert_eq!(layout.undo_number(), None);
}

#[test]
fn undoing_a_delete_keeps_the_changes_of_the_other_views() {
    let mut layout = Layout::with_plot_and_logs();
    layout.select_view_showing_traces();
    let plot = layout.selected.unwrap();
    // the log view is deleted, then the plot is renamed
    let logs = (layout.tree.tiles.iter())
        .find_map(|(&id, tile)| {
            matches!(tile, Tile::Pane(view) if view.view_type() == ViewType::Logs).then_some(id)
        })
        .unwrap();
    layout.delete(logs);
    let Some(Tile::Pane(view)) = layout.tree.tiles.get_mut(plot) else {
        panic!("the plot stays");
    };
    view.name = "Speed".to_owned();
    layout.undo_delete();
    assert!(layout.tree.tiles.get(logs).is_some());
    assert_eq!(layout.name(plot), "Speed");
}

const BEFORE_NESTING: &str = r#"{"name":"","kind":"Tabs","active":0,"children":[{"Group":{"name":"Main","kind":"Vertical","shares":[1.0,2.0],"children":[{"View":{"name":"Speed","kind":{"Plot":{"traces":["motor.speed_rpm"]}}}},{"Group":{"name":"Details","kind":"Tabs","active":1,"children":[{"View":{"name":"Log","kind":{"Logs":{}}}},{"Group":{"name":"Empty","kind":"Vertical","children":[]}}]}}]}}]}"#;

#[test]
fn groups_of_each_kind_hold_views_and_groups_at_every_depth() {
    let mut n = nested();
    let layout = &mut n.layout;
    assert_eq!(kind(layout, n.tabs2), GroupKind::Tabs);
    assert_eq!(kind(layout, n.tabs3), GroupKind::Tabs);
    assert_eq!(kind(layout, n.row), GroupKind::Horizontal);
    assert_eq!(kind(layout, n.page), GroupKind::Vertical);
    assert_eq!(children(layout, n.row), [n.table, n.tabs3]);

    layout.set_group_kind(n.row, GroupKind::Tabs);
    assert_eq!(kind(layout, n.row), GroupKind::Tabs);
    let table_tab = children(layout, n.row)[0];
    assert_eq!(children(layout, n.row), [table_tab, n.tabs3]);
    assert_tab_of(layout, table_tab, n.table);
    layout.set_group_kind(n.tabs3, GroupKind::Vertical);
    assert_eq!(kind(layout, n.tabs3), GroupKind::Vertical);
    assert_eq!(children(layout, n.tabs3), [n.states_tab, n.empty]);
    layout.set_group_kind(n.page, GroupKind::Horizontal);
    assert_eq!(kind(layout, n.page), GroupKind::Horizontal);
    assert_eq!(children(layout, n.page), [n.logs]);
}

#[test]
fn a_nested_tab_is_renamed_and_moved() {
    let mut n = nested();
    let layout = &mut n.layout;
    for (tile, old, new) in [(n.page, "Tab 2", "Motor"), (n.empty, "Tab 3", "Spare")] {
        layout.start_rename(tile);
        assert_eq!(layout.renaming.as_ref().unwrap().name, old);
        layout.renaming.as_mut().unwrap().name = new.to_owned();
        layout.end_rename(true);
        assert_eq!(layout.name(tile), new);
    }

    layout.drop_tile(n.page, n.plot_tab, Drop::Before);
    assert_eq!(children(layout, n.tabs2), [n.page, n.plot_tab]);
    layout.drop_tile(n.states_tab, n.empty, Drop::After);
    assert_eq!(children(layout, n.tabs3), [n.empty, n.states_tab]);
}

#[test]
fn a_nested_tab_is_moved_by_dragging_it() {
    let drag = |from: &str, to: &str| {
        let n = nested();
        let layout = Rc::new(RefCell::new(n.layout));
        let mut harness = center_harness(layout.clone());
        harness.run();
        let from = harness.get_by_label(from).rect().center();
        let to = harness.get_by_label(to).rect().left_center() + egui::vec2(4.0, 0.0);
        harness.drag_at(from);
        harness.run();
        harness.hover_at(from + egui::vec2(-20.0, 0.0));
        harness.run();
        harness.hover_at(to);
        harness.run();
        harness.drop_at(to);
        harness.run();
        drop(harness);
        (
            layout,
            n.tabs2,
            n.page,
            n.plot_tab,
            n.tabs3,
            n.empty,
            n.states_tab,
        )
    };
    let (layout, tabs2, page, plot, ..) = drag("Tab 2", "Plot 1 tab");
    assert_eq!(children(&layout.borrow(), tabs2), [page, plot]);
    let (layout, _, _, _, tabs3, empty, states) = drag("Tab 3", "States 1 tab");
    assert_eq!(children(&layout.borrow(), tabs3), [empty, states]);
}

#[test]
fn the_tab_of_a_nested_group_is_deleted_with_its_views_and_comes_back_by_undo() {
    let mut n = nested();
    let layout = &mut n.layout;
    let plot2 = layout.add_view_into(n.page, ViewType::Plot);
    let inner = layout.add_view_into(n.page, ViewType::Distribution);
    distribution(layout, inner).link = Some(view_id(plot2));
    let outer = layout.add_view_into(n.row, ViewType::Distribution);
    distribution(layout, outer).link = Some(view_id(plot2));

    layout.delete(n.page);
    assert_eq!(children(layout, n.tabs2), [n.plot_tab]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Tab 2"));
    assert_eq!(distribution(layout, outer).link, None);

    layout.undo_delete();
    assert_eq!(children(layout, n.tabs2), [n.plot_tab, n.page]);
    assert_eq!(children(layout, n.page), [n.logs, plot2, inner]);
    assert_eq!(distribution(layout, inner).link, Some(view_id(plot2)));
    assert_eq!(distribution(layout, outer).link, Some(view_id(plot2)));
    assert_eq!(layout.selected, Some(n.page));
    assert!(layout.tree.active_tiles().contains(&n.logs));
}

/// `layout` saved to JSON and loaded again.
fn through_json(layout: &Layout) -> (Layout, String) {
    let json = serde_json::to_string(&layout.to_saved()).unwrap();
    (
        Layout::from_saved(serde_json::from_str(&json).unwrap()),
        json,
    )
}

#[test]
fn nested_groups_survive_saving_and_loading() {
    let mut n = nested();
    n.layout.select(n.page);
    n.layout.select(n.empty);
    let (loaded, json) = through_json(&n.layout);
    let layout = &loaded;

    let tab = named(layout, "Tab 1");
    assert_eq!(names(layout, tab), ["XY 1", "Group 1", "Group 2"]);
    let tabs2 = named(layout, "Group 1");
    assert_eq!(names(layout, tabs2), ["Plot 1 tab", "Tab 2"]);
    assert_eq!(active(layout, tabs2), Some(named(layout, "Tab 2")));
    let row = named(layout, "Group 2");
    assert_eq!(names(layout, row), ["Table 1", "Group 3"]);
    assert_eq!(kind(layout, row), GroupKind::Horizontal);
    let tabs3 = named(layout, "Group 3");
    assert_eq!(names(layout, tabs3), ["States 1 tab", "Tab 3"]);
    assert_eq!(active(layout, tabs3), Some(named(layout, "Tab 3")));
    let empty = named(layout, "Tab 3");
    assert!(children(layout, empty).is_empty());
    assert_eq!(kind(layout, empty), GroupKind::Vertical);
    assert_eq!(kind(layout, tab), GroupKind::Vertical);
    assert_eq!(kind(layout, tabs2), GroupKind::Tabs);
    assert_eq!(kind(layout, tabs3), GroupKind::Tabs);
    assert_eq!(kind(layout, named(layout, "Tab 2")), GroupKind::Vertical);

    assert_eq!(through_json(layout).1, json);
}

/// The layout of the saved group of tabs `json`, as presets of version 2 hold it.
fn old_layout(json: &str) -> Layout {
    layout_of(file::Node::Group(serde_json::from_str(json).unwrap()))
}

/// The saved form of `layout`, a group.
fn saved_group(layout: &Layout) -> Group {
    match layout.to_saved() {
        Some(file::Node::Group(group)) => group,
        _ => panic!("the layout is no group"),
    }
}

#[test]
fn a_presets_file_with_nested_groups_from_before_loads_as_it_did() {
    let layout = old_layout(BEFORE_NESTING);
    let main = named(&layout, "Main");
    assert_eq!(kind(&layout, main), GroupKind::Vertical);
    assert_eq!(names(&layout, main), ["Speed", "Details"]);
    let saved = saved_group(&layout);
    assert_eq!(saved.children.len(), 1);
    let file::Node::Group(saved_main) = &saved.children[0] else {
        panic!("Main is no group");
    };
    assert_eq!(saved_main.shares, [1.0, 2.0]);
    let details = named(&layout, "Details");
    assert_eq!(kind(&layout, details), GroupKind::Tabs);
    assert_eq!(names(&layout, details), ["Log", "Empty"]);
    let empty = named(&layout, "Empty");
    assert_eq!(active(&layout, details), Some(empty));
    assert!(children(&layout, empty).is_empty());
}

/// A layout saved while views could be tabs: the view "Speed" as the first top tab, the
/// second open, and the views "Log" and "State" as the tabs of "Details" at depth 2, the
/// second open.
const VIEW_TABS: &str = r#"{"name":"","kind":"Tabs","active":1,"children":[{"View":{"name":"Speed","kind":{"Plot":{"traces":["motor.speed_rpm"]}}}},{"Group":{"name":"Main","kind":"Vertical","children":[{"Group":{"name":"Details","kind":"Tabs","active":1,"children":[{"View":{"name":"Log","kind":{"Logs":{}}}},{"View":{"name":"State","kind":{"States":{}}}}]}}]}}]}"#;

/// Whether a view is a tab in the saved `group` or below it.
fn has_view_tabs(group: &Group) -> bool {
    (group.children.iter()).any(|child| match child {
        file::Node::View(_) => group.kind == GroupKind::Tabs,
        file::Node::Group(child) => has_view_tabs(child),
    })
}

#[test]
fn a_layout_with_views_as_tabs_loads_with_each_in_a_tab_named_after_it() {
    let saved: Group = serde_json::from_str(VIEW_TABS).unwrap();
    assert!(has_view_tabs(&saved));
    let layout = old_layout(VIEW_TABS);
    let root = root(&layout);
    let details = named(&layout, "Details");
    let [speed, main] = children(&layout, root)[..] else {
        panic!("two top tabs");
    };
    let [log, state] = children(&layout, details)[..] else {
        panic!("two tabs");
    };
    for (tab, name) in [(speed, "Speed"), (log, "Log"), (state, "State")] {
        let view = children(&layout, tab)[0];
        assert_eq!(layout.view(view).unwrap().name, name);
        assert_tab_of(&layout, tab, view);
    }
    assert_eq!(main, named(&layout, "Main"));
    assert_eq!(active(&layout, root), Some(main));
    assert_eq!(active(&layout, details), Some(state));

    // saved in that form, which loads the same
    assert!(!has_view_tabs(&saved_group(&layout)));
    let (loaded, json) = through_json(&layout);
    assert_eq!(through_json(&loaded).1, json);
}

#[test]
fn no_action_leaves_a_view_as_a_tab() {
    type Action = fn(&mut Nested);
    let actions: [(&str, Action); 20] = [
        ("the fixture", |_| {}),
        ("a side drop", |n| {
            n.layout.drop_tile(n.xy, n.table, Drop::Side(Side::Bottom));
        }),
        ("a middle drop", |n| {
            n.layout.drop_tile(n.table, n.xy, Drop::Into)
        }),
        ("a middle drop in a nested tab", |n| {
            n.layout.drop_tile(n.xy, n.plot, Drop::Into);
        }),
        ("a middle drop on the only other view", |n| {
            let table = n.layout.add_view_into(n.page, ViewType::Table);
            n.layout.drop_tile(table, n.logs, Drop::Into);
        }),
        ("a drop on a tab header", |n| {
            n.layout.drop_tile(n.xy, n.plot_tab, Drop::Before);
            n.layout.drop_tile(n.table, n.tab, Drop::After);
        }),
        ("a drop on a tab row", |n| {
            n.layout.drop_tile(n.xy, n.tabs3, Drop::Into);
            let root = root(&n.layout);
            n.layout.drop_tile(n.table, root, Drop::Into);
        }),
        ("the +", |n| {
            n.layout.add_tab_to(n.tabs2);
        }),
        ("Add right and below", |n| {
            n.layout
                .add_view_beside(n.plot, Side::Right, ViewType::Table);
            n.layout
                .add_view_beside(n.page, Side::Bottom, ViewType::Plot);
        }),
        ("Empty group", |n| {
            n.layout.add_empty_group_beside(n.xy, Side::Right);
            n.layout.add_empty_group_beside(n.page, Side::Bottom);
        }),
        ("a view type in an empty tab", |n| {
            n.layout.add_view_into(n.empty, ViewType::Heatmap);
        }),
        ("a view type in an empty group of tabs", |n| {
            n.layout.set_group_kind(n.empty, GroupKind::Tabs);
            n.layout.add_view_into(n.empty, ViewType::Heatmap);
        }),
        ("a view from the menu bar into a group of tabs", |n| {
            n.layout.select(n.tabs2);
            n.layout.add_view(ViewType::Table);
        }),
        ("Arrange Tabs", |n| {
            n.layout.set_group_kind(n.tab, GroupKind::Tabs)
        }),
        ("a delete", |n| {
            n.layout.delete(n.plot);
            n.layout.delete(n.page);
        }),
        ("the undo of a delete of a view", |n| {
            n.layout.delete(n.plot);
            n.layout.undo_delete();
        }),
        ("the undo of a delete of a tab", |n| {
            n.layout.delete(n.page);
            n.layout.undo_delete();
        }),
        ("a load", |n| n.layout = through_json(&n.layout).0),
        ("a load of views as tabs", |n| {
            n.layout = old_layout(VIEW_TABS);
        }),
        (
            "a view from the menu bar into the outermost group of tabs",
            |n| {
                n.layout.select(root(&n.layout));
                n.layout.add_view(ViewType::Table);
            },
        ),
    ];
    for (case, action) in actions {
        let mut n = nested();
        action(&mut n);
        assert_tabs_are_groups(&n.layout, case);
    }
}

#[test]
fn a_group_left_empty_by_a_delete_is_removed_with_the_groups_above_it_it_empties() {
    // (a) a group in a tab
    let mut n = nested();
    let layout = &mut n.layout;
    let t = layout.add_view_beside(n.logs, Side::Right, ViewType::Table);
    let g = children(layout, n.page)[0];
    assert_eq!(children(layout, n.page), [g]);
    assert_eq!(kind(layout, g), GroupKind::Horizontal);
    assert_eq!(children(layout, g), [n.logs, t]);
    layout.delete(n.logs);
    layout.delete(t);
    assert!(layout.tree.tiles.get(g).is_none());
    // the tab it leaves empty too
    assert_eq!(children(layout, n.tabs2), [n.plot_tab]);
    // the group of one was replaced by the view, which the undo brings back
    layout.undo_delete();
    assert_eq!(children(layout, n.page), [t]);

    // (b) groups up to a group that is no tab
    let mut n = nested();
    let layout = &mut n.layout;
    let p = layout.add_view_beside(n.table, Side::Bottom, ViewType::Plot);
    let v = children(layout, n.row)[0];
    assert_eq!(children(layout, n.row), [v, n.tabs3]);
    assert_eq!(children(layout, v), [n.table, p]);
    layout.delete(n.tabs3);
    layout.delete(n.table);
    layout.delete(p);
    assert!(layout.tree.tiles.get(v).is_none());
    assert!(layout.tree.tiles.get(n.row).is_none());
    assert_eq!(children(layout, n.tab), [n.xy, n.tabs2]);
    layout.undo_delete();
    assert_eq!(children(layout, n.tab), [n.xy, n.tabs2, p]);
}

#[test]
fn a_group_left_empty_by_a_move_is_removed() {
    let mut n = nested();
    let layout = &mut n.layout;
    let t = layout.add_view_beside(n.logs, Side::Right, ViewType::Table);
    let g = children(layout, n.page)[0];
    layout.drop_tile(n.logs, n.xy, Drop::Side(Side::Bottom));
    layout.drop_tile(t, n.xy, Drop::Side(Side::Bottom));
    assert!(layout.tree.tiles.get(g).is_none());
    assert!(layout.tree.tiles.get(n.page).is_none());
    assert_eq!(children(layout, n.tabs2), [n.plot_tab]);
}

#[test]
fn a_tab_left_empty_by_a_delete_or_a_move_is_removed() {
    let mut n = nested();
    let layout = &mut n.layout;
    layout.select(n.plot);
    layout.delete(n.logs);
    assert!(layout.tree.tiles.get(n.page).is_none());
    assert_eq!(children(layout, n.tabs2), [n.plot_tab]);
    layout.undo_delete();
    assert_eq!(children(layout, n.tabs2), [n.plot_tab, n.page]);
    assert_eq!(children(layout, n.page), [n.logs]);
    assert_eq!(layout.selected, Some(n.logs));
    assert_eq!(active(layout, n.tabs2), Some(n.page));

    // the empty tab was not emptied by the move, so it stays
    layout.drop_tile(n.states, n.xy, Drop::Side(Side::Right));
    assert!(layout.tree.tiles.get(n.states_tab).is_none());
    assert_eq!(children(layout, n.tabs3), [n.empty]);
}

#[test]
fn a_nested_tab_group_without_tabs_is_removed() {
    let mut n = nested();
    let layout = &mut n.layout;
    layout.delete(n.states);
    layout.delete(n.empty);
    assert!(layout.tree.tiles.get(n.tabs3).is_none());
    assert_eq!(children(layout, n.tab), [n.xy, n.tabs2, n.table]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Tab 3"));
    layout.undo_delete();
    assert_eq!(children(layout, n.tabs3), [n.empty]);
    assert_eq!(layout.selected, Some(n.empty));

    let mut n = nested();
    let layout = &mut n.layout;
    layout.drop_tile(n.plot, n.xy, Drop::Side(Side::Bottom));
    layout.drop_tile(n.page, n.xy, Drop::Side(Side::Bottom));
    assert!(layout.tree.tiles.get(n.tabs2).is_none());

    // the outermost group too, which leaves the empty layout, and the undo brings it
    // back
    let mut n = nested();
    let tabs = root(&n.layout);
    n.layout.delete(n.tab);
    assert!(n.layout.tree.is_empty());
    n.layout.undo_delete();
    assert_eq!(children(&n.layout, tabs), [n.tab]);

    // a move of its last tab out of it, to its edge, leaves the tab as the layout
    let mut n = nested();
    n.layout.drop_tile(n.tab, tabs, Drop::Side(Side::Right));
    assert!(n.layout.tree.tiles.get(tabs).is_none());
    assert_eq!(root(&n.layout), n.tab);
    assert_eq!(children(&n.layout, n.tab), [n.xy, n.tabs2, n.row]);
}

#[test]
fn side_drops_at_depth_3_and_4_go_next_to_the_view_or_group_with_it() {
    let mut n = nested();
    n.layout.drop_tile(n.xy, n.table, Drop::Side(Side::Left));
    assert_eq!(children(&n.layout, n.row), [n.xy, n.table, n.tabs3]);

    let mut n = nested();
    let layout = &mut n.layout;
    layout.drop_tile(n.xy, n.table, Drop::Side(Side::Bottom));
    let v = children(layout, n.row)[0];
    assert_eq!(children(layout, n.row), [v, n.tabs3]);
    assert_eq!(kind(layout, v), GroupKind::Vertical);
    assert_eq!(children(layout, v), [n.table, n.xy]);
    assert_eq!(layout.name(v), "Group 4");

    let mut n = nested();
    let layout = &mut n.layout;
    // in a tab, the view forms a group in it, or goes next to the view in it
    layout.drop_tile(n.table, n.states, Drop::Side(Side::Right));
    let h = children(layout, n.states_tab)[0];
    assert_eq!(children(layout, n.states_tab), [h]);
    assert_eq!(kind(layout, h), GroupKind::Horizontal);
    assert_eq!(children(layout, h), [n.states, n.table]);
    layout.drop_tile(n.table, n.states, Drop::Side(Side::Top));
    assert_eq!(kind(layout, h), GroupKind::Vertical);
    assert_eq!(children(layout, h), [n.table, n.states]);
    layout.drop_tile(n.xy, n.plot, Drop::Side(Side::Bottom));
    assert_eq!(children(layout, n.plot_tab), [n.plot, n.xy]);
    assert_eq!(children(layout, n.tabs2), [n.plot_tab, n.page]);
}

#[test]
fn a_middle_drop_makes_a_tab_group_in_the_place_of_the_view() {
    // the view dropped on at depth 2, 3 and 4, and alone in a nested tab, where it nests
    // again
    for case in 0..4 {
        let mut n = nested();
        // not the table onto the XY: the row it leaves would be replaced by its other
        // child
        let cases = [
            (n.states, n.xy),
            (n.xy, n.table),
            (n.xy, n.logs),
            (n.xy, n.plot),
        ];
        let (dragged, target) = cases[case];
        let layout = &mut n.layout;
        let parent = layout.parent(target).unwrap();
        let mut expected = children(layout, parent);
        let index = expected.iter().position(|&id| id == target).unwrap();
        layout.drop_tile(dragged, target, Drop::Into);
        let g = children(layout, parent)[index];
        expected[index] = g;
        assert_eq!(children(layout, parent), expected);
        assert_two_tabs(layout, g, target, dragged);
        assert_eq!(layout.name(g), "Group 4");
        assert_eq!(layout.selected, Some(dragged));
    }
}

#[test]
fn a_middle_drop_on_the_only_other_child_turns_the_group_into_tabs() {
    let (mut layout, tab, plot, logs) = default_layout();
    layout.drop_tile(logs, plot, Drop::Into);
    assert_two_tabs(&layout, tab, plot, logs);
    assert_eq!(children(&layout, root(&layout)), [tab]);

    let mut n = nested();
    n.layout.drop_tile(n.tabs3, n.table, Drop::Into);
    assert_eq!(kind(&n.layout, n.row), GroupKind::Tabs);
    let table_tab = children(&n.layout, n.row)[0];
    assert_eq!(children(&n.layout, n.row), [table_tab, n.tabs3]);
    assert_tab_of(&n.layout, table_tab, n.table);
    assert_eq!(active(&n.layout, n.row), Some(n.tabs3));
}

#[test]
fn a_group_is_not_dropped_into_itself_at_any_depth() {
    let mut n = nested();
    let before = serde_json::to_string(&n.layout.to_saved()).unwrap();
    n.layout.drop_tile(n.row, n.states, Drop::Into);
    n.layout.drop_tile(n.tabs2, n.logs, Drop::Side(Side::Left));
    n.layout.drop_tile(n.tabs3, n.tabs3, Drop::Into);
    assert_eq!(serde_json::to_string(&n.layout.to_saved()).unwrap(), before);
}

#[test]
fn dropping_on_a_tab_row_adds_a_tab_at_every_depth() {
    // on a tab, before or after it: the dragged view in a new tab, the dragged group as
    // it is, at depth 3, 4 and at the top level
    for case in 0..6 {
        let mut n = nested();
        let cases = [
            (n.xy, n.plot_tab, Drop::Before),
            (n.table, n.page, Drop::After),
            (n.xy, n.empty, Drop::Before),
            (n.table, n.tab, Drop::After),
            (n.row, n.page, Drop::After),
            (n.page, n.states_tab, Drop::Before),
        ];
        let (dragged, tab, drop) = cases[case];
        let layout = &mut n.layout;
        let group = layout.parent(tab).unwrap();
        let mut expected = children(layout, group);
        let index = expected.iter().position(|&id| id == tab).unwrap();
        let index = index + usize::from(drop == Drop::After);
        layout.drop_tile(dragged, tab, drop);
        let new = children(layout, group)[index];
        expected.insert(index, new);
        assert_eq!(children(layout, group), expected);
        if layout.view(dragged).is_some() {
            assert_tab_of(layout, new, dragged);
        } else {
            assert_eq!(new, dragged);
        }
    }

    // into a group of tabs, as on the empty part of its row: the last tab, opened
    let mut n = nested();
    let layout = &mut n.layout;
    layout.drop_tile(n.xy, n.tabs3, Drop::Into);
    let new = children(layout, n.tabs3)[2];
    assert_eq!(children(layout, n.tabs3), [n.states_tab, n.empty, new]);
    assert_tab_of(layout, new, n.xy);
    assert_eq!(active(layout, n.tabs3), Some(new));
    assert_eq!(layout.selected, Some(n.xy));
    layout.drop_tile(n.row, n.tabs2, Drop::Into);
    assert_eq!(children(layout, n.tabs2), [n.plot_tab, n.page, n.row]);
    let root = root(layout);
    layout.drop_tile(n.table, root, Drop::Into);
    let new = children(layout, root)[1];
    assert_eq!(children(layout, root), [n.tab, new]);
    assert_tab_of(layout, new, n.table);
}

#[test]
fn dropping_onto_an_empty_tab_puts_it_in() {
    let mut n = nested();
    n.layout.drop_tile(n.xy, n.empty, Drop::Into);
    assert_eq!(children(&n.layout, n.empty), [n.xy]);
    assert_eq!(children(&n.layout, n.tabs3), [n.states_tab, n.empty]);
}

/// The one of the nodes labelled `label` whose centre lies in `rect`, e.g. the + of one of
/// several tab bars.
fn button_in<'h>(
    harness: &'h Harness<'static>,
    label: &'h str,
    rect: egui::Rect,
) -> egui_kittest::Node<'h> {
    harness
        .get_all_by_label(label)
        .find(|node| rect.contains(node.rect().center()))
        .unwrap_or_else(|| panic!("no {label} in {rect:?}"))
}

/// The rect of `tile_id` after the harness ran.
fn rect_of(layout: &Rc<RefCell<Layout>>, tile_id: TileId) -> egui::Rect {
    layout.borrow().tree.tiles.rect(tile_id).expect("shown")
}

/// A harness of the nested layout, and what it shows.
fn nested_harness(
    builder: egui_kittest::HarnessBuilder,
) -> (Rc<RefCell<Layout>>, Nested2, Harness<'static>) {
    let n = nested();
    let ids = Nested2 {
        tab: n.tab,
        xy: n.xy,
        tabs2: n.tabs2,
        plot_tab: n.plot_tab,
        plot: n.plot,
        page: n.page,
        row: n.row,
        table: n.table,
        tabs3: n.tabs3,
        states_tab: n.states_tab,
        states: n.states,
        empty: n.empty,
    };
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness_with(layout.clone(), builder);
    harness.run();
    (layout, ids, harness)
}

/// The ids of `Nested` without the layout.
#[derive(Clone, Copy)]
struct Nested2 {
    tab: TileId,
    xy: TileId,
    tabs2: TileId,
    plot_tab: TileId,
    plot: TileId,
    page: TileId,
    row: TileId,
    table: TileId,
    tabs3: TileId,
    states_tab: TileId,
    states: TileId,
    empty: TileId,
}

fn default_builder() -> egui_kittest::HarnessBuilder {
    Harness::builder()
        .with_context_setup(crate::widgets::theme::install)
        .with_size(egui::vec2(800.0, 600.0))
}

fn assert_new_tab(layout: &Layout, group: TileId, tab: TileId, name: &str) {
    assert_eq!(layout.name(tab), name);
    assert_eq!(kind(layout, tab), GroupKind::Vertical);
    assert!(children(layout, tab).is_empty());
    assert_eq!(children(layout, group).last(), Some(&tab));
    assert_eq!(active(layout, group), Some(tab));
    assert_eq!(layout.selected, Some(tab));
}

#[test]
fn the_plus_adds_an_empty_tab_at_the_end_of_its_group() {
    let mut n = nested();
    let new = n.layout.add_tab_to(n.tabs3);
    assert_eq!(children(&n.layout, n.tabs3), [n.states_tab, n.empty, new]);
    assert_new_tab(&n.layout, n.tabs3, new, "Tab 4");
    let new = n.layout.add_tab_to(n.tabs2);
    assert_eq!(children(&n.layout, n.tabs2), [n.plot_tab, n.page, new]);
    assert_new_tab(&n.layout, n.tabs2, new, "Tab 5");
}

#[test]
fn the_plus_of_a_nested_tab_bar_adds_a_tab_and_opens_it() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let plus = egui_phosphor::regular::PLUS;
    button_in(&harness, plus, rect_of(&layout, n.tabs3)).click();
    harness.run();
    {
        let layout = layout.borrow();
        let new = *children(&layout, n.tabs3).last().unwrap();
        assert_eq!(children(&layout, n.tabs3).len(), 3);
        assert_new_tab(&layout, n.tabs3, new, "Tab 4");
    }
    let top = harness
        .get_all_by_label(plus)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap();
    top.click();
    harness.run();
    let layout = layout.borrow();
    let root = children(&layout, root(&layout));
    assert_eq!(root.len(), 2);
    assert_eq!(layout.name(root[1]), "Tab 5");
}

#[test]
fn nested_tabs_are_opened_selected_and_renamed_by_clicks() {
    for (label, group) in [("Tab 2", 2), ("Tab 3", 3)] {
        let builder = default_builder().with_step_dt(0.04);
        let (layout, n, mut harness) = nested_harness(builder);
        let (group, tab, first) = if group == 2 {
            (n.tabs2, n.page, n.plot_tab)
        } else {
            (n.tabs3, n.empty, n.states_tab)
        };
        let wait = |harness: &mut Harness<'_>| {
            for _ in 0..25 {
                harness.step();
            }
        };
        let selected_before = layout.borrow().selected;
        assert_eq!(active(&layout.borrow(), group), Some(first));
        harness.get_by_label(label).click();
        wait(&mut harness);
        assert_eq!(active(&layout.borrow(), group), Some(tab));
        assert_eq!(layout.borrow().selected, selected_before);
        harness.get_by_label(label).click();
        wait(&mut harness);
        assert_eq!(layout.borrow().selected, Some(tab));
        assert!(layout.borrow().renaming.is_none());
        harness.get_by_label(label).click();
        harness.get_by_label(label).click();
        harness.run();
        let renaming = layout.borrow().renaming.as_ref().map(|r| r.tile_id);
        assert_eq!(renaming, Some(tab));
    }
}

#[test]
fn the_cross_on_a_hovered_nested_tab_deletes_it() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    harness.get_by_label("Tab 2").hover();
    harness.run();
    harness.get_by_label(egui_phosphor::regular::X).click();
    harness.run();
    let mut layout = layout.borrow_mut();
    assert_eq!(children(&layout, n.tabs2), [n.plot_tab]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Tab 2"));
    layout.undo_delete();
    assert_eq!(children(&layout, n.tabs2), [n.plot_tab, n.page]);
}

#[test]
fn a_nested_tab_tells_how_to_rename_and_move_it() {
    let (_, _, mut harness) = nested_harness(default_builder());
    harness.get_by_label("States 1 tab").hover();
    harness.run();
    harness.get_by_label("Double-click to rename, drag to move, right-click for more");
}

#[test]
fn empty_group_from_the_menu_adds_a_tab_group_with_one_empty_tab() {
    let check = |n: &Nested, new: TileId, group_name: &str| {
        let g = n.layout.parent(new).unwrap();
        assert_eq!(kind(&n.layout, g), GroupKind::Tabs);
        assert_eq!(n.layout.name(g), group_name);
        assert_eq!(children(&n.layout, g), [new]);
        assert_eq!(n.layout.name(new), "Tab 4");
        assert_eq!(kind(&n.layout, new), GroupKind::Vertical);
        assert!(children(&n.layout, new).is_empty());
        assert_eq!(n.layout.selected, Some(new));
        assert_eq!(active(&n.layout, g), Some(new));
        g
    };
    let mut n = nested();
    let new = n.layout.add_empty_group_beside(n.xy, Side::Bottom);
    let g = check(&n, new, "Group 4");
    assert_eq!(children(&n.layout, n.tab), [n.xy, g, n.tabs2, n.row]);
    let mut n = nested();
    let new = n.layout.add_empty_group_beside(n.xy, Side::Right);
    let g = check(&n, new, "Group 4");
    let h = n.layout.parent(g).unwrap();
    assert_eq!(children(&n.layout, n.tab), [h, n.tabs2, n.row]);
    assert_eq!(kind(&n.layout, h), GroupKind::Horizontal);
    assert_eq!(n.layout.name(h), "Group 5");
    assert_eq!(children(&n.layout, h), [n.xy, g]);

    let mut n = nested();
    let new = n.layout.add_empty_group_beside(n.table, Side::Right);
    let g = check(&n, new, "Group 4");
    assert_eq!(children(&n.layout, n.row), [n.table, g, n.tabs3]);

    let mut n = nested();
    let new = n.layout.add_empty_group_beside(n.states, Side::Bottom);
    let g = check(&n, new, "Group 4");
    let v = children(&n.layout, n.tabs3)[0];
    assert_eq!(children(&n.layout, n.tabs3), [v, n.empty]);
    assert_eq!(kind(&n.layout, v), GroupKind::Vertical);
    assert_eq!(children(&n.layout, v), [n.states, g]);

    // beside a view that is the whole layout
    let mut layout = layout_of(view_node(ViewType::Plot, "Plot 1"));
    let plot = root(&layout);
    let new = layout.add_empty_group_beside(plot, Side::Right);
    let g = layout.parent(new).unwrap();
    let h = root(&layout);
    assert_eq!(children(&layout, h), [plot, g]);
    assert_eq!(kind(&layout, h), GroupKind::Horizontal);
    assert_eq!(kind(&layout, g), GroupKind::Tabs);
}

#[test]
fn add_right_and_below_on_a_tab_go_at_the_side_of_its_whole_group() {
    let mut n = nested();
    let l = &mut n.layout;
    let t = l.add_view_beside(n.page, Side::Right, ViewType::Table);
    assert_eq!(kind(l, n.page), GroupKind::Horizontal);
    assert_eq!(children(l, n.page), [n.logs, t]);
    assert_eq!(l.name(n.page), "Tab 2");
    assert_eq!(children(l, n.tabs2), [n.plot_tab, n.page]);
    let p = l.add_view_beside(n.page, Side::Right, ViewType::Plot);
    assert_eq!(children(l, n.page), [n.logs, t, p]);
    let g = l.add_empty_group_beside(n.page, Side::Bottom);
    let g = l.parent(g).unwrap();
    assert_eq!(kind(l, n.page), GroupKind::Vertical);
    let inner = children(l, n.page)[0];
    assert_eq!(children(l, n.page), [inner, g]);
    assert_eq!(kind(l, inner), GroupKind::Horizontal);
    assert_eq!(children(l, inner), [n.logs, t, p]);
    assert!(l.name(inner).starts_with("Group "));

    let mut n = nested();
    let p = n
        .layout
        .add_view_beside(n.empty, Side::Right, ViewType::Plot);
    assert_eq!(kind(&n.layout, n.empty), GroupKind::Horizontal);
    assert_eq!(children(&n.layout, n.empty), [p]);

    let mut n = nested();
    n.layout.set_group_kind(n.page, GroupKind::Tabs);
    let t = n
        .layout
        .add_view_beside(n.page, Side::Right, ViewType::Table);
    assert_eq!(kind(&n.layout, n.page), GroupKind::Horizontal);
    let inner = children(&n.layout, n.page)[0];
    assert_eq!(children(&n.layout, n.page), [inner, t]);
    assert_eq!(kind(&n.layout, inner), GroupKind::Tabs);
    let logs_tab = children(&n.layout, inner)[0];
    assert_eq!(children(&n.layout, inner), [logs_tab]);
    assert_tab_of(&n.layout, logs_tab, n.logs);
    assert_eq!(active(&n.layout, inner), Some(logs_tab));

    // a tab of the outermost group in the same way
    let mut n = nested();
    let t = n
        .layout
        .add_view_beside(n.tab, Side::Right, ViewType::Table);
    let inner = children(&n.layout, n.tab)[0];
    assert_eq!(children(&n.layout, n.tab), [inner, t]);
    assert_eq!(kind(&n.layout, n.tab), GroupKind::Horizontal);
    assert_eq!(children(&n.layout, inner), [n.xy, n.tabs2, n.row]);
    assert_eq!(children(&n.layout, root(&n.layout)), [n.tab]);
}

#[test]
fn the_menus_list_the_view_types_then_empty_group_at_every_level() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    harness.get_by_label("XY 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Add below").hover();
    harness.run();
    for view_type in ViewType::all() {
        harness.get_by_label(&format!("{} {}", view_type.icon(), view_type.name()));
    }
    let actions_label = format!("{} {}", ViewType::Actions.icon(), ViewType::Actions.name());
    let actions = harness.get_by_label(&actions_label);
    let group = harness.get_by_label_contains("Empty group");
    assert!(group.rect().top() > actions.rect().top());
    group.click();
    harness.run();
    {
        let layout = layout.borrow();
        let g = children(&layout, n.tab)[1];
        assert_eq!(children(&layout, n.tab), [n.xy, g, n.tabs2, n.row]);
    }

    harness.get_by_label("Tab 2").click_secondary();
    harness.run();
    harness.get_by_label_contains("Add right").hover();
    harness.run();
    harness.get_by_label_contains("Empty group").click();
    harness.run();
    {
        let layout = layout.borrow();
        let g = children(&layout, n.page)[1];
        assert_eq!(kind(&layout, n.page), GroupKind::Horizontal);
        assert_eq!(layout.name(children(&layout, n.page)[0]), "Logs 1");
        assert_eq!(kind(&layout, g), GroupKind::Tabs);
    }

    // a tab of the outermost group
    harness.get_by_label("Tab 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Add right");
    harness.get_by_label_contains("Add below").hover();
    harness.run();
    harness.get_by_label_contains("Empty group");
}

/// Drags the tile with the title `from` to `to` and drops it there.
fn drag_to(harness: &mut Harness<'_>, from: &str, to: egui::Pos2) {
    let title = harness.get_by_label(from).rect().center();
    harness.drag_at(title);
    harness.run();
    harness.hover_at(title + egui::vec2(40.0, 40.0));
    harness.run();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
}

/// A point in the empty part of the tab row of `group`, left of its right end.
fn empty_row_of(layout: &Rc<RefCell<Layout>>, group: TileId) -> egui::Pos2 {
    let rect = rect_of(layout, group);
    egui::pos2(rect.right() - 20.0, rect.top() + 14.0)
}

#[test]
fn dragging_a_view_to_the_middle_of_another_stacks_them_as_tabs() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let to = rect_of(&layout, n.table).center();
    drag_to(&mut harness, "XY 1", to);
    let layout = layout.borrow();
    let g = children(&layout, n.row)[0];
    assert_eq!(children(&layout, n.row), [g, n.tabs3]);
    assert_two_tabs(&layout, g, n.table, n.xy);
    assert_eq!(layout.selected, Some(n.xy));
}

#[test]
fn dropping_on_the_empty_part_of_a_nested_tab_row_adds_the_last_tab() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let to = empty_row_of(&layout, n.tabs2);
    drag_to(&mut harness, "XY 1", to);
    let layout = layout.borrow();
    let new = children(&layout, n.tabs2)[2];
    assert_eq!(children(&layout, n.tabs2), [n.plot_tab, n.page, new]);
    assert_tab_of(&layout, new, n.xy);
    assert_eq!(active(&layout, n.tabs2), Some(new));
}

#[test]
fn hovering_a_nested_tab_while_dragging_opens_it_and_an_empty_tab_takes_the_drop() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let title = harness.get_by_label("XY 1").rect().center();
    harness.drag_at(title);
    harness.run();
    harness.hover_at(title + egui::vec2(40.0, 40.0));
    harness.run();
    harness.hover_at(harness.get_by_label("Tab 3").rect().center());
    harness.run();
    assert_eq!(active(&layout.borrow(), n.tabs3), Some(n.empty));
    let to = rect_of(&layout, n.empty).center();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
    assert_eq!(children(&layout.borrow(), n.empty), [n.xy]);
}

#[test]
fn the_empty_part_of_a_tab_row_drags_nothing_and_has_no_menu() {
    for outermost in [false, true] {
        empty_row_drags_nothing_and_has_no_menu(outermost);
    }
}

/// See [`the_empty_part_of_a_tab_row_drags_nothing_and_has_no_menu`], on the row of
/// the outermost group or of a nested one.
fn empty_row_drags_nothing_and_has_no_menu(outermost: bool) {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let group = if outermost {
        root(&layout.borrow())
    } else {
        n.tabs2
    };
    let from = empty_row_of(&layout, group);
    harness.drag_at(from);
    harness.run();
    harness.hover_at(from + egui::vec2(-30.0, 40.0));
    harness.run();
    let to = rect_of(&layout, n.table).center();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
    {
        let layout = layout.borrow();
        assert_eq!(children(&layout, n.tab), [n.xy, n.tabs2, n.row]);
        assert_eq!(children(&layout, n.tabs2), [n.plot_tab, n.page]);
        assert_eq!(children(&layout, n.row), [n.table, n.tabs3]);
    }
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
    }
    assert!(harness.query_by_label_contains("Rename").is_none());
    assert!(harness.query_by_label_contains("Delete").is_none());
}

/// The tab of a new layout, empty, shown in a harness of `size` in `theme`.
fn empty_tab_harness(
    size: egui::Vec2,
    theme: egui::Theme,
) -> (Rc<RefCell<Layout>>, TileId, Harness<'static>) {
    let (mut layout, _, _, _) = default_layout();
    let tab = add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    // in a larger screen, so that the menu of the smallest picker fits on it
    let builder = Harness::builder()
        .with_context_setup(crate::widgets::theme::install)
        .with_size(size + egui::vec2(0.0, 300.0))
        .with_theme(theme);
    let mut harness = center_harness_in(layout.clone(), builder, Some(size));
    harness.run();
    (layout, tab, harness)
}

/// Asserts that `tab` holds one Heatmap and that it is selected.
fn assert_holds_a_heatmap(layout: &Rc<RefCell<Layout>>, tab: TileId) {
    let layout = layout.borrow();
    let views = children(&layout, tab);
    assert_eq!(views.len(), 1);
    assert_eq!(
        layout.view(views[0]).unwrap().view_type(),
        ViewType::Heatmap
    );
    assert_eq!(layout.selected, Some(views[0]));
}

#[test]
fn a_small_empty_tab_shows_the_view_types_as_icons() {
    let (layout, tab, mut harness) =
        empty_tab_harness(egui::vec2(300.0, 160.0), egui::Theme::Light);
    assert!(harness.query_by_label("Heatmap").is_none());
    let icon = ViewType::Heatmap.icon();
    harness.get_by_label(icon).hover();
    harness.run();
    harness.run();
    harness.get_by_label("Heatmap");
    harness.get_by_label(icon).click();
    harness.run();
    assert_holds_a_heatmap(&layout, tab);
}

#[test]
fn the_picker_on_the_canvas_is_a_card_with_the_chosen_fill_under_the_pointer() {
    let list = (egui::vec2(800.0, 400.0), ViewType::Heatmap.name());
    let icons = (egui::vec2(300.0, 160.0), ViewType::Heatmap.icon());
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for (size, label) in [list, icons] {
            let (_, _, mut harness) = empty_tab_harness(size, theme);
            let tokens = harness.ctx.global_style().visuals.tokens();
            // the fills painted on the button, none with an edge
            let fills = |harness: &Harness<'_>| {
                let button = harness.get_by_label(label).rect();
                let rects = theme::tests::painted_rects(&harness.output().shapes);
                let on = rects.into_iter().filter(|shape| shape.rect == button);
                (on.map(|shape| (shape.fill, shape.stroke.is_empty()))).collect::<Vec<_>>()
            };
            let case = format!("{theme:?}, {label}");
            assert_eq!(fills(&harness), [(tokens.card, true)], "{case}");
            harness.get_by_label(label).hover();
            harness.run();
            let hovered = [(tokens.card, true), (tokens.selected, true)];
            assert_eq!(fills(&harness), hovered, "{case}");
        }
    }
}

#[test]
fn a_tiny_empty_tab_shows_the_view_types_in_a_menu() {
    let (layout, tab, mut harness) = empty_tab_harness(egui::vec2(300.0, 80.0), egui::Theme::Light);
    for view_type in ViewType::all() {
        assert!(harness.query_by_label(view_type.icon()).is_none());
    }
    harness.get_by_label_contains("Add a view").click();
    harness.run();
    harness.get_by_label_contains("Heatmap").click();
    harness.run();
    assert_holds_a_heatmap(&layout, tab);
}

/// Asserts that the Heatmap icon lies in the card of `group`, below its tab row, and in
/// `tab`, then clicks it.
fn click_the_heatmap_icon_in(
    layout: &Rc<RefCell<Layout>>,
    harness: &mut Harness<'static>,
    group: TileId,
    tab: TileId,
) {
    // the form with icons, not the list with names
    assert!(harness.query_by_label("Heatmap").is_none());
    let icon = harness.get_by_label(ViewType::Heatmap.icon());
    let rect = icon.rect();
    assert!(rect_of(layout, tab).contains_rect(rect));
    let card = rect_of(layout, group);
    assert!(card.contains_rect(rect));
    assert!(rect.top() >= card.top() + TAB_BAR_HEIGHT);
    icon.click();
    harness.run();
}

#[test]
fn an_empty_nested_tab_shows_the_view_types_and_takes_a_view() {
    let mut n = nested();
    n.layout.select(n.empty);
    let (tabs3, empty) = (n.tabs3, n.empty);
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    click_the_heatmap_icon_in(&layout, &mut harness, tabs3, empty);
    {
        let layout = layout.borrow();
        let views = children(&layout, empty);
        assert_eq!(views.len(), 1);
        assert_eq!(
            layout.view(views[0]).unwrap().view_type(),
            ViewType::Heatmap
        );
    }

    // the new tab of a group at depth 2
    let mut n = nested();
    let new = n.layout.add_tab_to(n.tabs2);
    let tabs2 = n.tabs2;
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    click_the_heatmap_icon_in(&layout, &mut harness, tabs2, new);
    assert_eq!(children(&layout.borrow(), new).len(), 1);
}

#[test]
fn an_empty_nested_tab_stays_until_filled_or_deleted() {
    // added by the + and by Empty group
    let adds: [fn(&mut Nested) -> TileId; 2] = [
        |n| n.layout.add_tab_to(n.tabs2),
        |n| n.layout.add_empty_group_beside(n.xy, Side::Bottom),
    ];
    for add in adds {
        let mut n = nested();
        let tab = add(&mut n);
        let layout = &mut n.layout;
        layout.delete(n.table);
        layout.drop_tile(n.logs, n.xy, Drop::Side(Side::Bottom));
        assert!(children(layout, tab).is_empty());
        layout.set_name(tab, "Spare".to_owned());
        assert_eq!(layout.name(tab), "Spare");
        layout.delete(tab);
        assert!(layout.tree.tiles.get(tab).is_none());
        layout.undo_delete();
        assert!(children(layout, tab).is_empty());

        // filled, then emptied
        let view = layout.add_view_into(tab, ViewType::Plot);
        layout.delete(view);
        assert!(layout.tree.tiles.get(tab).is_none());
    }
}

#[test]
fn the_plus_of_a_nested_tab_bar_opens_a_tab_that_shows_the_view_types() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    let plus = egui_phosphor::regular::PLUS;
    button_in(&harness, plus, rect_of(&layout, n.tabs2)).click();
    harness.run();
    let new = *children(&layout.borrow(), n.tabs2).last().unwrap();
    click_the_heatmap_icon_in(&layout, &mut harness, n.tabs2, new);
    assert_eq!(children(&layout.borrow(), new).len(), 1);
}

#[test]
fn nested_tabs_lie_in_the_title_row_of_one_card() {
    let (layout, n, harness) = nested_harness(default_builder());
    let tabs = [
        (n.tabs3, "States 1 tab", n.states),
        (n.tabs2, "Plot 1 tab", n.plot),
        (root(&layout.borrow()), "Tab 1", n.tab),
    ];
    for (group, label, view) in tabs {
        let r = rect_of(&layout, group);
        let b = harness
            .get_all_by_label(label)
            .map(|node| node.rect())
            .find(|rect| r.contains(rect.center()))
            .unwrap_or_else(|| panic!("no {label} in {r:?}"));
        assert!(b.top() >= r.top() - 0.5, "{label}: {b:?} in {r:?}");
        assert!(b.bottom() <= r.top() + TAB_BAR_HEIGHT + 0.5);
        let body = rect_of(&layout, view);
        assert!((body.top() - (r.top() + TAB_BAR_HEIGHT + theme::DROP_BAND)).abs() < 0.5);
        assert!((body.left() - r.left()).abs() < 0.5);
        assert!((body.right() - r.right()).abs() < 0.5);
    }
}

#[test]
fn a_view_alone_in_a_nested_tab_shows_its_title_bar() {
    let (layout, n, harness) = nested_harness(default_builder());
    for (title, view) in [("Plot 1", n.plot), ("States 1", n.states)] {
        let card = rect_of(&layout, view);
        let bar = card.with_max_y(card.top() + TITLE_BAR_HEIGHT);
        let rect = harness.get_by_label(title).rect();
        assert!(bar.contains_rect(rect), "{title}: {rect:?} in {bar:?}");
    }
}

/// A harness of a layout of one top tab holding `top`, and the layout.
fn top_tab_harness(top: Vec<file::Node>) -> (Rc<RefCell<Layout>>, Harness<'static>) {
    let tab = group_node("Tab 1", GroupKind::Horizontal, None, top);
    let saved = group_node("", GroupKind::Tabs, Some(0), vec![tab]);
    let layout = Rc::new(RefCell::new(layout_of(saved)));
    let mut harness = center_harness_with(layout.clone(), default_builder());
    harness.run();
    (layout, harness)
}

fn tabs_node(name: &str, open: usize, children: Vec<file::Node>) -> file::Node {
    group_node(name, GroupKind::Tabs, Some(open), children)
}

#[test]
fn a_tabbed_card_starts_as_high_as_the_card_of_a_view_beside_it() {
    let tabs = tabs_node(
        "Group 1",
        0,
        vec![
            tab_node(ViewType::Plot, "Plot 1"),
            tab_node(ViewType::Logs, "Logs 1"),
        ],
    );
    let (layout, harness) = top_tab_harness(vec![view_node(ViewType::Table, "Table 1"), tabs]);
    let (plain, tabbed) = (
        named(&layout.borrow(), "Table 1"),
        named(&layout.borrow(), "Group 1"),
    );
    let (plain, tabbed) = (rect_of(&layout, plain), rect_of(&layout, tabbed));
    assert!((plain.top() - tabbed.top()).abs() < 0.5);
    // the padding under the top tabs, which the tab row of the card starts after
    let top = harness.get_by_label("Tab 1").rect();
    assert!(tabbed.top() >= top.bottom() + theme::DROP_BAND);
    let row = harness.get_by_label("Plot 1 tab").rect();
    assert!(row.top() >= tabbed.top() && row.bottom() <= tabbed.top() + TAB_BAR_HEIGHT);
}

/// A harness of the group of tabs "Inner", holding "Plot 1" and "Logs 1", as the open
/// tab of "Outer", in the open tab of the outermost group: each fills the open tab of the
/// one around it.
fn nested_tab_groups_harness() -> (Rc<RefCell<Layout>>, Harness<'static>) {
    let inner = tabs_node(
        "Inner",
        0,
        vec![
            tab_node(ViewType::Plot, "Plot 1"),
            tab_node(ViewType::Logs, "Logs 1"),
        ],
    );
    let outer = tabs_node(
        "Outer",
        0,
        vec![inner, tab_node(ViewType::Table, "Table 1")],
    );
    top_tab_harness(vec![outer])
}

#[test]
fn a_tab_group_in_the_open_tab_of_a_tabbed_card_lies_inside_its_padding() {
    let (layout, harness) = nested_tab_groups_harness();
    let outer = rect_of(&layout, named(&layout.borrow(), "Outer"));
    let inner = rect_of(&layout, named(&layout.borrow(), "Inner"));
    assert!(outer.contains_rect(inner));
    assert!(inner.top() >= outer.top() + TAB_BAR_HEIGHT + theme::DROP_BAND - 0.5);
    // laid out over the side padding of the outer card, the tabs keep to its own card
    let row = harness.get_by_label("Plot 1 tab").rect();
    assert!(inner.contains_rect(row));
    assert!(row.left() >= inner.left() + theme::DROP_BAND - 0.5);
}

#[test]
fn the_remaining_open_tab_of_a_card_is_marked_open_in_the_frame_the_open_tab_leaves() {
    let (layout, n, mut harness) = nested_harness(default_builder());
    layout
        .borrow_mut()
        .drop_tile(n.states, n.xy, Drop::Side(Side::Right));
    harness.step();
    let row =
        rect_of(&layout, n.tabs3).with_max_y(rect_of(&layout, n.tabs3).top() + TAB_BAR_HEIGHT);
    let open = chosen_rects(&harness)
        .into_iter()
        .filter(|rect| row.contains(rect.center()))
        .count();
    assert_eq!(open, 1);
}

/// The rects painted in the fill of what is chosen, without an edge.
fn chosen_rects(harness: &Harness<'_>) -> Vec<egui::Rect> {
    let visuals = &harness.ctx.global_style().visuals;
    let shapes = &harness.output().shapes;
    (theme::tests::painted_rects(shapes).into_iter())
        .filter(|shape| shape.fill == visuals.tokens().selected && shape.stroke.is_empty())
        .map(|shape| shape.rect)
        .collect()
}

#[test]
fn the_selected_view_has_the_chosen_fill_on_its_title_bar_and_the_edge_on_its_card() {
    let (mut layout, _, plot, _) = default_layout();
    layout.select(plot);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    // the card of the view lies inside the padding of its group of tabs
    let visuals = &harness.ctx.global_style().visuals;
    let shapes = &harness.output().shapes;
    let card = (theme::tests::painted_rects(shapes).into_iter())
        .find(|shape| {
            shape.stroke == egui::Stroke::new(1.0, visuals.tokens().text_faint)
                && shape.fill.a() == 0
        })
        .expect("the edge of the selected view")
        .rect;
    assert!(rect_of(&layout, plot).contains_rect(card));
    let bar = card.with_max_y(card.top() + TITLE_BAR_HEIGHT);
    assert!(chosen_rects(&harness).contains(&bar));
}

#[test]
fn a_tab_group_is_a_frame_on_the_canvas_and_only_views_are_cards() {
    for (theme, tokens) in [
        (egui::Theme::Light, &theme::LIGHT),
        (egui::Theme::Dark, &theme::DARK),
    ] {
        let (layout, n, mut harness) = nested_harness(default_builder().with_theme(theme));
        // the empty tab of the group nested deepest, open
        harness.get_by_label("Tab 3").click();
        harness.run();
        let shapes = &harness.output().shapes;
        let rects = theme::tests::painted_rects(shapes);
        let painted = |rect: egui::Rect, fill: egui::Color32| {
            rects
                .iter()
                .any(|shape| shape.rect == rect && shape.fill == fill)
        };
        // the outermost group, one in its open tab and one nested in a row in it
        for group in [root(&layout.borrow()), n.tabs2, n.tabs3] {
            let tile = rect_of(&layout, group);
            let case = format!("{theme:?}, {group:?}");
            let frame = (rects.iter())
                .find(|shape| {
                    shape.stroke == egui::Stroke::new(1.0, tokens.border_strong)
                        && shape.fill == egui::Color32::TRANSPARENT
                        && (shape.rect.top() - tile.top()).abs() < 0.5
                        && tile.expand(0.5).contains_rect(shape.rect)
                })
                .unwrap_or_else(|| panic!("{case}: no edge"))
                .rect;
            assert!(painted(frame, tokens.canvas), "{case}");
            let row = frame.with_max_y(frame.top() + TAB_BAR_HEIGHT);
            assert!(painted(row, tokens.card), "{case}");
            // no line under the tab row
            let line =
                egui::Rect::from_x_y_ranges(row.x_range(), row.bottom() - 1.0..=row.bottom());
            assert!(!rects.iter().any(|shape| shape.rect == line), "{case}");
            // no card behind the body, which shows in the padding around the open tab
            let body = frame.with_min_y(row.bottom());
            let behind = |shape: &&egui::epaint::RectShape| {
                shape.fill == tokens.card && shape.rect.contains_rect(body)
            };
            assert!(!rects.iter().any(behind), "{case}");
        }
        // the views at depth 2, 3 and 4 are cards, without an edge as none is selected
        for view in [n.xy, n.table, n.plot] {
            assert_ne!(layout.borrow().selected, Some(view));
            let tile = rect_of(&layout, view);
            let card = (rects.iter())
                .find(|shape| {
                    shape.fill == tokens.card
                        && (shape.rect.top() - tile.top()).abs() < 0.5
                        && tile.contains_rect(shape.rect)
                })
                .unwrap_or_else(|| panic!("{theme:?}, {view:?}: no card"))
                .rect;
            let edged =
                |shape: &&egui::epaint::RectShape| shape.rect == card && !shape.stroke.is_empty();
            assert!(!rects.iter().any(edged), "{theme:?}, {view:?}");
        }
    }
}

#[test]
fn groups_of_tabs_are_made_only_by_the_user() {
    // a row of a plot and a column of two views, without groups of tabs
    let bare = || {
        let column = group_node(
            "Column",
            GroupKind::Vertical,
            None,
            vec![
                view_node(ViewType::Logs, "Logs 1"),
                view_node(ViewType::Table, "Table 1"),
            ],
        );
        let row = vec![view_node(ViewType::Plot, "Plot 1"), column];
        layout_of(group_node("Row", GroupKind::Horizontal, None, row))
    };
    // what is done, and how many groups of tabs it makes
    type Action = fn(&mut Layout);
    let actions: [(&str, Action, usize); 8] = [
        ("a delete", |l| l.delete(named(l, "Logs 1")), 0),
        ("a delete of it all", |l| l.delete(root(l)), 0),
        (
            "a move",
            |l| {
                l.drop_tile(
                    named(l, "Table 1"),
                    named(l, "Plot 1"),
                    Drop::Side(Side::Top),
                );
            },
            0,
        ),
        (
            "Clear layout and an add",
            |l| {
                l.clear();
                l.add_view(ViewType::Plot);
            },
            0,
        ),
        (
            "adds",
            |l| {
                l.add_view(ViewType::Plot);
                l.selected = None;
                l.add_view(ViewType::Plot);
                l.add_view_beside(named(l, "Column"), Side::Bottom, ViewType::Xy);
            },
            0,
        ),
        (
            "a middle drop",
            |l| {
                l.drop_tile(named(l, "Table 1"), named(l, "Plot 1"), Drop::Into);
            },
            1,
        ),
        (
            "Arrange Tabs",
            |l| l.set_group_kind(named(l, "Column"), GroupKind::Tabs),
            1,
        ),
        (
            "Empty group",
            |l| {
                l.add_empty_group_beside(named(l, "Plot 1"), Side::Right);
            },
            1,
        ),
    ];
    for (case, action, made) in actions {
        let mut layout = bare();
        action(&mut layout);
        assert_eq!(tab_groups(&layout), made, "{case}");
    }
}

#[test]
fn a_split_left_with_one_child_is_replaced_by_it() {
    // at depth 3, by a delete, its undo and a move out
    let mut n = nested();
    n.layout.select(n.table);
    n.layout.delete(n.tabs3);
    assert!(n.layout.tree.tiles.get(n.row).is_none());
    assert_eq!(children(&n.layout, n.tab), [n.xy, n.tabs2, n.table]);
    assert_eq!(n.layout.selected, Some(n.table));
    n.layout.undo_delete();
    assert_eq!(children(&n.layout, n.row), [n.table, n.tabs3]);
    n.layout.drop_tile(n.table, n.xy, Drop::Side(Side::Bottom));
    assert!(n.layout.tree.tiles.get(n.row).is_none());
    assert_eq!(
        children(&n.layout, n.tab),
        [n.xy, n.table, n.tabs2, n.tabs3]
    );
    // a tab of one view and a group of tabs of one tab stay
    n.layout.delete(n.empty);
    assert_eq!(children(&n.layout, n.tabs3), [n.states_tab]);
    assert_eq!(children(&n.layout, n.states_tab), [n.states]);

    // at the outermost place, by a delete, its undo and a move out
    let pages = group_node(
        "Pages",
        GroupKind::Tabs,
        Some(0),
        vec![tab_node(ViewType::Logs, "Logs 1")],
    );
    let row = vec![view_node(ViewType::Plot, "Plot 1"), pages];
    let mut layout = layout_of(group_node("Row", GroupKind::Horizontal, None, row));
    let (row, plot, pages) = (
        root(&layout),
        named(&layout, "Plot 1"),
        named(&layout, "Pages"),
    );
    layout.delete(plot);
    assert_eq!(root(&layout), pages);
    layout.undo_delete();
    assert_eq!(children(&layout, row), [plot, pages]);
    layout.drop_tile(plot, named(&layout, "Logs 1 tab"), Drop::Into);
    assert_eq!(root(&layout), pages);
    assert_eq!(layout.selected, Some(plot));

    // and on load, at the outermost place and nested
    let column = |child| group_node("Column", GroupKind::Vertical, None, vec![child]);
    let layout = layout_of(column(view_node(ViewType::Plot, "Plot 1")));
    assert_eq!(layout.name(root(&layout)), "Plot 1");
    let tab = group_node(
        "Tab 1",
        GroupKind::Vertical,
        None,
        vec![column(view_node(ViewType::Logs, "Logs 1"))],
    );
    let layout = layout_of(group_node("Pages", GroupKind::Tabs, Some(0), vec![tab]));
    assert_eq!(names(&layout, named(&layout, "Tab 1")), ["Logs 1"]);

    // a tab of one view dropped outside a tab row lands as that view, and the layout
    // saves and loads as it is
    let saved = |layout: &Layout| serde_json::to_string(&layout.to_saved()).unwrap();
    let mut n = nested();
    let outermost = root(&n.layout);
    n.layout
        .drop_tile(n.page, outermost, Drop::Side(Side::Right));
    assert!(n.layout.tree.tiles.get(n.page).is_none());
    assert!(!n.layout.group_names.contains_key(&n.page));
    assert_eq!(children(&n.layout, root(&n.layout)), [outermost, n.logs]);
    assert_eq!(n.layout.selected, Some(n.logs));
    let json = saved(&n.layout);
    let loaded = Layout::from_saved(serde_json::from_str(&json).unwrap());
    assert_eq!(saved(&loaded), json);

    // Arrange as a split on a group of tabs of one tab leaves no split of one
    let pages = vec![tab_node(ViewType::Logs, "Logs 1")];
    let mut layout = layout_of(group_node("Pages", GroupKind::Tabs, Some(0), pages));
    layout.set_group_kind(root(&layout), GroupKind::Horizontal);
    assert_eq!(root(&layout), named(&layout, "Logs 1"));
    let json = saved(&layout);
    assert_eq!(
        saved(&Layout::from_saved(serde_json::from_str(&json).unwrap())),
        json
    );
}

#[test]
fn drops_on_a_view_that_is_the_whole_layout_group_it_with_the_dropped_one() {
    for (drop, group_kind) in [
        (Drop::Side(Side::Left), GroupKind::Horizontal),
        (Drop::Side(Side::Bottom), GroupKind::Vertical),
        (Drop::Into, GroupKind::Tabs),
    ] {
        let mut layout = layout_of(view_node(ViewType::Plot, "Plot 1"));
        let plot = root(&layout);
        let logs = layout.new_view(ViewType::Logs);
        layout.drop_tile(logs, plot, drop);
        let group = root(&layout);
        assert_eq!(kind(&layout, group), group_kind);
        match drop {
            Drop::Into => assert_two_tabs(&layout, group, plot, logs),
            Drop::Side(Side::Left) => assert_eq!(children(&layout, group), [logs, plot]),
            _ => assert_eq!(children(&layout, group), [plot, logs]),
        }
    }

    // a tab of one view dragged by its tab lands at the side of a view as that view
    let mut n = nested();
    n.layout.drop_tile(n.page, n.table, Drop::Side(Side::Top));
    let column = n.layout.parent(n.logs).unwrap();
    assert_eq!(kind(&n.layout, column), GroupKind::Vertical);
    assert_eq!(children(&n.layout, column), [n.logs, n.table]);
}

#[test]
fn a_drop_at_the_edge_of_a_group_of_tabs_puts_it_beside_the_group() {
    // views and tabs, from elsewhere and from the group itself, at each side of the
    // outermost group and of groups at depth 2 and 3
    for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
        for case in 0..6 {
            let mut n = nested();
            let outermost = root(&n.layout);
            let (dragged, target) = [
                (n.xy, outermost),
                (n.page, outermost),
                (n.xy, n.tabs2),
                (n.plot, n.tabs2),
                (n.page, n.tabs3),
                (n.states, n.tabs3),
            ][case];
            n.layout.drop_tile(dragged, target, Drop::Side(side));
            // a tab of one view lands as that view
            let dragged = if dragged == n.page { n.logs } else { dragged };
            let layout = &n.layout;
            let parent = layout.parent(target).unwrap();
            assert_eq!(layout.parent(dragged), Some(parent), "{case} {side:?}");
            assert_eq!(kind(layout, parent), side.kind(), "{case} {side:?}");
            let at = |id| children(layout, parent).iter().position(|&c| c == id);
            let next = |id| at(id).map(|index| index + 1);
            if side.is_after() {
                assert_eq!(at(dragged), next(target), "{case} {side:?}");
            } else {
                assert_eq!(next(dragged), at(target), "{case} {side:?}");
            }
        }
    }

    // the tab the view left goes if it was its last view, the group if it was its
    // last tab, nested and at the outermost place
    let mut n = nested();
    n.layout.drop_tile(n.plot, n.tabs2, Drop::Side(Side::Top));
    assert!(n.layout.tree.tiles.get(n.plot_tab).is_none());
    assert_eq!(children(&n.layout, n.tabs2), [n.page]);
    n.layout.delete(n.empty);
    n.layout
        .drop_tile(n.states, n.tabs3, Drop::Side(Side::Right));
    assert!(n.layout.tree.tiles.get(n.tabs3).is_none());
    assert_eq!(children(&n.layout, n.row), [n.table, n.states]);
    let pages = vec![tab_node(ViewType::Logs, "Logs 1")];
    let mut layout = layout_of(group_node("Pages", GroupKind::Tabs, Some(0), pages));
    let (pages, logs) = (root(&layout), named(&layout, "Logs 1"));
    layout.drop_tile(logs, pages, Drop::Side(Side::Left));
    assert_eq!(root(&layout), logs);
    assert!(layout.tree.tiles.get(pages).is_none());
}

#[test]
fn dragging_to_the_edge_of_a_group_of_tabs_puts_the_view_beside_it() {
    // to the top band of another group, nested
    let (layout, n, mut harness) = nested_harness(default_builder());
    let group = rect_of(&layout, n.tabs3);
    let to = egui::pos2(group.center().x, group.top() + TAB_BAR_HEIGHT + 4.0);
    drag_to(&mut harness, "XY 1", to);
    {
        let layout = layout.borrow();
        let column = layout.parent(n.tabs3).unwrap();
        assert_eq!(kind(&layout, column), GroupKind::Vertical);
        assert_eq!(children(&layout, column), [n.xy, n.tabs3]);
    }

    // by the bands of three groups nested in each other, each in the padding of the one
    // around it, on the right and at the top: what is dragged, beside which it lands, at
    // which side; on the right one band further in for each group further in, then the view
    let depths = ["", "Outer", "Inner", "Plot 1"];
    let rows = [
        ("Plot 1", "", Side::Right),
        ("Plot 1", "Outer", Side::Right),
        ("Plot 1", "Inner", Side::Right),
        ("Logs 1 tab", "Inner", Side::Right),
        ("Logs 1 tab", "Plot 1", Side::Right),
        ("Plot 1", "", Side::Top),
        ("Plot 1", "Outer", Side::Top),
        ("Plot 1", "Inner", Side::Top),
    ];
    for (dragged, beside, side) in rows {
        let (layout, mut harness) = nested_tab_groups_harness();
        // the outermost group has no name
        let id = |name: &str| match name {
            "" => root(&layout.borrow()),
            name => named(&layout.borrow(), name),
        };
        let outermost = rect_of(&layout, id(""));
        let to = if side == Side::Top {
            let top = rect_of(&layout, id(beside)).top();
            egui::pos2(outermost.center().x, top + TAB_BAR_HEIGHT + 4.0)
        } else {
            let depth = depths.iter().position(|&name| name == beside).unwrap() as f32;
            let x = outermost.right() - depth * theme::DROP_BAND - 4.0;
            egui::pos2(x, outermost.center().y)
        };
        let beside = id(beside);
        drag_to(&mut harness, dragged, to);
        let layout = layout.borrow();
        // a tab of one view lands as that view
        let landed = named(&layout, dragged.trim_end_matches(" tab"));
        let parent = layout.parent(beside).unwrap();
        let case = format!("{dragged} at {to:?}");
        assert_eq!(layout.parent(landed), Some(parent), "{case}");
        assert_eq!(kind(&layout, parent), side.kind(), "{case}");
        let at = |id| children(&layout, parent).iter().position(|&c| c == id);
        let next = |id| at(id).map(|index| index + 1);
        if side.is_after() {
            assert_eq!(at(landed), next(beside), "{case}");
        } else {
            assert_eq!(next(landed), at(beside), "{case}");
        }
    }
}

#[test]
fn dragging_a_view_or_a_tab_onto_a_tab_row_adds_it_as_a_tab_there() {
    // what is dragged, where to, into which group and at which place there
    type Place = fn(&Harness<'_>, &Rc<RefCell<Layout>>, Nested2) -> (egui::Pos2, TileId, usize);
    fn left(harness: &Harness<'_>, tab: &str) -> egui::Pos2 {
        harness.get_by_label(tab).rect().left_center() + egui::vec2(4.0, 0.0)
    }
    fn right(harness: &Harness<'_>, tab: &str) -> egui::Pos2 {
        harness.get_by_label(tab).rect().right_center() - egui::vec2(4.0, 0.0)
    }
    let drops: [(&str, Place); 4] = [
        ("Table 1", |h, l, _| {
            (right(h, "Tab 1"), root(&l.borrow()), 1)
        }),
        ("Tab 3", |_, l, _| {
            let outermost = root(&l.borrow());
            (empty_row_of(l, outermost), outermost, 1)
        }),
        ("XY 1", |h, _, n| (left(h, "Plot 1 tab"), n.tabs2, 0)),
        ("Tab 2", |h, _, n| (right(h, "States 1 tab"), n.tabs3, 1)),
    ];
    for (dragged, place) in drops {
        let (layout, n, mut harness) = nested_harness(default_builder());
        let dragged = named(&layout.borrow(), dragged);
        let (to, group, index) = place(&harness, &layout, n);
        let title = harness
            .get_by_label(layout.borrow().name(dragged))
            .rect()
            .center();
        harness.drag_at(title);
        harness.run();
        harness.hover_at(title + egui::vec2(-20.0, 20.0));
        harness.run();
        harness.hover_at(to);
        harness.run();
        harness.drop_at(to);
        harness.run();
        let layout = layout.borrow();
        let placed = children(&layout, group)[index];
        if layout.view(dragged).is_some() {
            assert_tab_of(&layout, placed, dragged);
        } else {
            assert_eq!(placed, dragged);
        }
    }
}
