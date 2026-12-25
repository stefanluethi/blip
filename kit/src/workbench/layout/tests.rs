use super::*;
use crate::store::MemoryStore;
use crate::widgets::testing::{drag, harness_builder, hover_tooltip};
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
    pub plot: TileId,
    pub logs: TileId,
    pub row: TileId,
    pub table: TileId,
    pub tabs3: TileId,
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

/// The tree of `tile_id` in short: a view by its name, a group by the first letter of
/// its kind and its name, with its children in brackets.
fn shape(layout: &Layout, tile_id: TileId) -> String {
    let Some(container) = layout.container(tile_id) else {
        return layout.name(tile_id).to_owned();
    };
    let children: Vec<String> = (container.children())
        .map(|&child| shape(layout, child))
        .collect();
    let kind = &GroupKind::of(container).name()[..1];
    let name = layout.name(tile_id);
    format!("{kind}:{name}[{}]", children.join(", "))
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
                    view_node(ViewType::Plot, "Plot 1"),
                    view_node(ViewType::Logs, "Logs 1"),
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
                            view_node(ViewType::States, "States 1"),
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
/// root   Tabs, open: tab                              depth 0
/// tab    "Tab 1"    Vertical [xy, tabs2, row]         1
/// xy     "XY 1"     view                              2
/// tabs2  "Group 1"  Tabs [plot, logs], open: plot     2
/// plot   "Plot 1"   view, a tab                       3
/// logs   "Logs 1"   view, a tab                       3
/// row    "Group 2"  Horizontal [table, tabs3]         2
/// table  "Table 1"  view                              3
/// tabs3  "Group 3"  Tabs [states, empty], open: states 3
/// states "States 1" view, a tab                       4
/// empty  "Tab 3"    Vertical [], an empty tab         4
/// ```
pub(super) fn nested() -> Nested {
    let layout = Layout::from_saved(nested_saved());
    Nested {
        tab: named(&layout, "Tab 1"),
        xy: named(&layout, "XY 1"),
        tabs2: named(&layout, "Group 1"),
        plot: named(&layout, "Plot 1"),
        logs: named(&layout, "Logs 1"),
        row: named(&layout, "Group 2"),
        table: named(&layout, "Table 1"),
        tabs3: named(&layout, "Group 3"),
        states: named(&layout, "States 1"),
        empty: named(&layout, "Tab 3"),
        layout,
    }
}

#[test]
fn the_default_layout_is_empty() {
    // verifies REQ_LAY_BARE
    let layout = Layout::default();
    assert!(layout.tree.is_empty());
    assert!(layout.to_saved().is_none());
    assert_eq!(layout.selected, None);
}

#[test]
fn a_view_added_at_a_side_across_the_group_is_grouped_with_the_view() {
    // verifies REQ_LAY_ADD_MENU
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
    // verifies REQ_LAY_ADD_MENU
    let (mut layout, tab, plot, logs) = default_layout();
    let states = layout.add_view_beside(plot, Side::Bottom, ViewType::States);
    assert_eq!(children(&layout, tab), [plot, states, logs]);
    assert_eq!(layout.name(states), "States 1");
}

#[test]
fn deleting_the_last_view_of_the_layout_leaves_the_empty_layout() {
    // verifies REQ_LAY_PRUNE, REQ_LAY_UNDO
    // in the last tab of the outermost group of tabs, which holds the view left
    let (mut layout, _, plot, logs) = default_layout();
    let tabs = root(&layout);
    layout.delete(plot);
    layout.delete(logs);
    assert!(layout.tree.is_empty());
    layout.undo_delete();
    assert_eq!(root(&layout), tabs);
    assert_eq!(children(&layout, tabs), [logs]);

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
fn double_clicking_a_tab_renames_it_and_a_click_only_selects_it() {
    // verifies REQ_LAY_TABS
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
    let mut harness = harness_builder(egui::vec2(800.0, 600.0))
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
        harness_builder(egui::vec2(800.0, 600.0)).with_size(egui::vec2(800.0, 600.0)),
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

/// The shares of the first group of the top level of `layout`, as it is saved.
fn saved_shares(layout: &Layout) -> Vec<f32> {
    match &saved_group(layout).children[0] {
        file::Node::Group(group) => group.shares.clone(),
        file::Node::View(_) => panic!("the first child is no group"),
    }
}

#[test]
fn dragging_the_line_between_two_views_resizes_them_and_is_saved() {
    // verifies REQ_LAY_SPLIT, REQ_LAY_UNDO
    let (mut layout, tab, plot, logs) = default_layout();
    let table = layout.add_view_into(tab, ViewType::Table);
    layout.delete(table);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let rects = || {
        let tiles = &layout.borrow().tree.tiles;
        (tiles.rect(plot).unwrap(), tiles.rect(logs).unwrap())
    };
    let (top, bottom) = rects();
    assert_eq!(saved_shares(&layout.borrow()), [1.0, 1.0]);
    assert!(layout.borrow().can_undo_delete());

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
    // undoing the delete before it would lose the sizes
    assert!(!layout.borrow().can_undo_delete());
}

#[test]
fn the_plus_after_the_tabs_adds_a_tab_and_opens_it() {
    // verifies REQ_LAY_TABS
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
    // verifies REQ_LAY_EMPTY
    let (mut layout, _, _, _) = default_layout();
    add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Heatmap").click();
    harness.run();

    let layout = layout.borrow();
    assert_holds_a_heatmap(&layout, root(&layout));
}

#[test]
fn a_view_type_clicked_in_the_empty_layout_is_the_whole_layout() {
    // verifies REQ_LAY_BARE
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
    // verifies REQ_LAY_ADD_MENU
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
    // verifies REQ_LAY_NEST
    let (mut layout, _, plot, _) = default_layout();
    layout.start_rename(plot);
    layout.remove(plot);
    assert!(layout.renaming.is_none());
}

#[test]
fn the_menu_of_a_title_deletes_the_view() {
    // verifies REQ_LAY_COLLAPSE
    let (layout, _, plot, logs) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    harness.get_by_label("Logs 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Delete").click();
    harness.run();

    // the tab holds the view left
    let layout = layout.borrow();
    assert_eq!(children(&layout, root(&layout)), [plot]);
    assert!(layout.view(logs).is_none());
}

#[test]
fn the_menu_of_a_tab_deletes_the_tab_with_its_views() {
    // verifies REQ_LAY_TABS
    let (mut layout, tab, plot, _) = default_layout();
    let second = add_tab(&mut layout);
    let second = layout.add_view_into(second, ViewType::Table);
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
    // verifies REQ_LAY_NEST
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
    // verifies REQ_LAY_TABS
    let (mut layout, tab, plot, _) = default_layout();
    let second = add_tab(&mut layout);
    layout.add_view_into(second, ViewType::Table);
    layout.select(plot);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();

    // the tab that holds the new view
    harness.get_by_label("Table 1").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(plot));
    harness.get_by_label("Tab 1").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(plot));
    harness.get_by_label("Tab 1").click();
    harness.run();
    assert_eq!(layout.borrow().selected, Some(tab));
}

#[test]
fn a_selected_view_in_a_tab_that_is_not_open_has_no_edge() {
    // verifies REQ_APP_HL_CHOSEN
    let held = vec![
        view_node(ViewType::Logs, "Logs 1"),
        view_node(ViewType::Table, "Table 1"),
    ];
    let tabs = vec![
        view_node(ViewType::Plot, "Plot 1"),
        group_node("Tab 2", GroupKind::Vertical, None, held),
    ];
    let pages = group_node("Pages", GroupKind::Tabs, Some(0), tabs);
    let mut layout = layout_of(group_node("Root", GroupKind::Tabs, Some(0), vec![pages]));
    let plot = named(&layout, "Plot 1");
    layout.select(plot);
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    // the card of the group of tabs, which the view in the open tab fills below the bar
    let pages = rect_of(&layout, named(&layout.borrow(), "Pages"));
    let edges = |harness: &Harness<'static>| -> Vec<egui::Rect> {
        let faint = harness.ctx.global_style().visuals.tokens().text_faint;
        (crate::widgets::testing::painted_rects(&harness.output().shapes).into_iter())
            .filter(|shape| shape.stroke == egui::Stroke::new(1.0, faint))
            .map(|shape| shape.rect)
            .collect()
    };
    assert_eq!(edges(&harness), [pages]);
    // the tab that holds a group, which frames the group of tabs
    harness.get_by_label("Tab 2").click();
    harness.run();
    assert_eq!(edges(&harness), []);
    harness.get_by_label("Plot 1").click();
    harness.run();
    assert_eq!(edges(&harness), [pages]);
    assert_eq!(layout.borrow().selected, Some(plot));
}

#[test]
fn the_scroll_arrows_of_a_row_of_tabs_that_overflows_are_centred_on_it() {
    let views = (1..=12)
        .map(|i| view_node(ViewType::Logs, &format!("Logs {i}")))
        .collect();
    let tabs = group_node("Root", GroupKind::Tabs, Some(0), views);
    let layout = Rc::new(RefCell::new(layout_of(tabs)));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let row = rect_of(&layout, root(&layout.borrow()));
    let centre = row.top() + TAB_BAR_HEIGHT / 2.0;
    let arrow = harness.get_by_label("Scroll tabs right").rect();
    let tab = harness.get_by_label("Logs 1").rect();
    assert_eq!((arrow.center().y, tab.center().y), (centre, centre));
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
    // verifies REQ_LAY_ADD_VIEW, REQ_LAY_BARE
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
    assert_eq!(children(&layout, tabs), [tab, table]);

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

    // with nothing selected, at the right of the whole layout; a group keeps its name and
    // place, what it held moves into a new group
    let views = || {
        vec![
            view_node(ViewType::Plot, "Plot 1"),
            view_node(ViewType::Logs, "Logs 1"),
        ]
    };
    let wholes = [
        (
            view_node(ViewType::Plot, "Plot 1"),
            "H:Group 1[Plot 1, Table 1]",
        ),
        (
            group_node("Rows", GroupKind::Vertical, None, views()),
            "H:Rows[V:Group 1[Plot 1, Logs 1], Table 1]",
        ),
        (
            group_node("Pages", GroupKind::Tabs, Some(0), views()),
            "H:Pages[T:Group 1[Plot 1, Logs 1], Table 1]",
        ),
    ];
    for (whole, after) in wholes {
        let mut layout = layout_of(whole);
        added(&mut layout, None);
        assert_eq!(shape(&layout, root(&layout)), after);
    }
}

#[test]
fn the_menu_button_of_a_title_opens_its_menu() {
    // verifies REQ_LAY_COLLAPSE
    let (layout, _, plot, logs) = default_layout();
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
    assert_eq!(children(&layout, root(&layout)), [plot]);
    assert!(layout.view(logs).is_none());
}

#[test]
fn clicking_a_title_renames_the_view_without_moving_it() {
    // verifies REQ_LAY_NEST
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
fn clicking_another_title_keeps_the_name_typed_and_renames_that_view() {
    // verifies REQ_LAY_NEST
    // the title clicked is painted after the field of the name typed, and before it
    for clicked_after in [true, false] {
        let (layout, _, plot, logs) = default_layout();
        let (typed, clicked) = if clicked_after {
            ((plot, "Plot 1"), (logs, "Logs 1"))
        } else {
            ((logs, "Logs 1"), (plot, "Plot 1"))
        };
        let layout = Rc::new(RefCell::new(layout));
        let mut harness = center_harness(layout.clone());
        harness.run();
        harness.get_by_label(typed.1).click();
        harness.run();
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.event(egui::Event::Text("Motor".to_owned()));
        harness.run();
        harness.get_by_label(clicked.1).click();
        harness.run();
        let layout = layout.borrow();
        assert_eq!(layout.name(typed.0), "Motor", "{typed:?}");
        assert_eq!(layout.name(clicked.0), clicked.1);
        let renaming = layout.renaming.as_ref().map(|renaming| renaming.tile_id);
        assert_eq!(renaming, Some(clicked.0), "{clicked:?}");
    }
}

#[test]
fn removing_a_group_removes_its_views() {
    // verifies REQ_LAY_PRUNE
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
    // verifies REQ_VIS_HIST_LINK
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
    // verifies REQ_VIS_HIST_LINK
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
    // verifies REQ_VIS_HIST_LINK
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
    // verifies REQ_VIS_HIST_SAVED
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
    // verifies REQ_LAY_UNDO, REQ_LIB_LAYOUT_UNDO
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
    // verifies REQ_LAY_UNDO
    let (mut layout, tab, plot, logs) = default_layout();
    let second = add_tab(&mut layout);
    let second = layout.add_view_into(second, ViewType::Table);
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
    // verifies REQ_LAY_UNDO, REQ_LIB_LAYOUT_UNDO
    let (mut layout, _, plot, logs) = default_layout();
    layout.delete(plot);
    layout.delete(logs);
    layout.undo_delete();
    // the tab that held both holds the view left
    assert_eq!(children(&layout, root(&layout)), [logs]);
    assert!(!layout.can_undo_delete());
}

#[test]
fn changing_the_layout_after_a_delete_forgets_the_undo() {
    // verifies REQ_LAY_UNDO
    // the tab that held the plot is gone, the rows change the outermost group
    let changes: [fn(&mut Layout); 4] = [
        |layout| layout.add_view(ViewType::Table),
        |layout| {
            add_tab(layout);
        },
        |layout| layout.set_group_kind(root(layout), GroupKind::Horizontal),
        |layout| layout.set_name(root(layout), "Main".to_owned()),
    ];
    for change in changes {
        let (mut layout, _, plot, _) = default_layout();
        layout.delete(plot);
        assert!(layout.container(root(&layout)).is_some());
        change(&mut layout);
        assert!(!layout.can_undo_delete());
        layout.undo_delete();
        assert!(layout.view(plot).is_none());
    }
}

#[test]
fn clearing_the_layout_can_be_undone() {
    // verifies REQ_LAY_UNDO, REQ_LIB_LAYOUT_UNDO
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
    // verifies REQ_LAY_UNDO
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
    // verifies REQ_LIB_LAYOUT_UNDO
    let (mut layout, tab, plot, logs) = default_layout();
    layout.selected = None;
    layout.delete_selected();
    assert_eq!(children(&layout, tab), [plot, logs]);
    assert!(!layout.can_undo_delete());
    assert_eq!(layout.take_deleted(), None);
}

#[test]
fn renaming_the_selected_view_opens_its_tab() {
    // verifies REQ_LIB_LAYOUT_UNDO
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
    // verifies REQ_LAY_TABS, REQ_LAY_UNDO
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
    // verifies REQ_LAY_TABS
    let (layout, _, _, _) = default_layout();
    let layout = Rc::new(RefCell::new(layout));
    let mut harness = center_harness(layout);
    harness.run();
    let at = harness.get_by_label("Tab 1").rect().center();
    hover_tooltip(&mut harness, at);
    harness.get_by_label("Double-click to rename, drag to move, right-click for more");
}

#[test]
fn each_delete_has_its_own_undo_number() {
    // verifies REQ_LIB_LAYOUT_UNDO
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
    // verifies REQ_LAY_UNDO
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

    // a link to a view that was not deleted, set to None since
    let (mut layout, tab, plot, logs) = default_layout();
    let shown = layout.add_view_into(tab, ViewType::Distribution);
    distribution(&mut layout, shown).link = Some(view_id(plot));
    layout.delete(logs);
    distribution(&mut layout, shown).link = None;
    layout.undo_delete();
    assert!(layout.view(logs).is_some());
    assert_eq!(distribution(&mut layout, shown).link, None);
}

const BEFORE_NESTING: &str = r#"{"name":"","kind":"Tabs","active":0,"children":[{"Group":{"name":"Main","kind":"Vertical","shares":[1.0,2.0],"children":[{"View":{"name":"Speed","kind":{"Plot":{"traces":["motor.speed_rpm"]}}}},{"Group":{"name":"Details","kind":"Tabs","active":1,"children":[{"View":{"name":"Log","kind":{"Logs":{}}}},{"Group":{"name":"Empty","kind":"Vertical","children":[]}}]}}]}}]}"#;

#[test]
fn groups_of_each_kind_hold_views_and_groups_at_every_depth() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut n = nested();
    let layout = &mut n.layout;
    assert_eq!(kind(layout, n.tabs2), GroupKind::Tabs);
    assert_eq!(kind(layout, n.tabs3), GroupKind::Tabs);
    assert_eq!(kind(layout, n.row), GroupKind::Horizontal);
    assert_eq!(children(layout, n.row), [n.table, n.tabs3]);

    layout.set_group_kind(n.row, GroupKind::Tabs);
    assert_eq!(kind(layout, n.row), GroupKind::Tabs);
    assert_eq!(children(layout, n.row), [n.table, n.tabs3]);
    layout.set_group_kind(n.tabs3, GroupKind::Horizontal);
    assert_eq!(kind(layout, n.tabs3), GroupKind::Horizontal);
    assert_eq!(children(layout, n.tabs3), [n.states, n.empty]);
    layout.set_group_kind(n.tab, GroupKind::Horizontal);
    assert_eq!(kind(layout, n.tab), GroupKind::Horizontal);
    assert_eq!(children(layout, n.tab), [n.xy, n.tabs2, n.row]);
}

#[test]
fn a_nested_tab_is_renamed() {
    // verifies REQ_LAY_NEST, REQ_LAY_TABS
    let mut n = nested();
    let layout = &mut n.layout;
    for (tile, old, new) in [(n.logs, "Logs 1", "Motor"), (n.empty, "Tab 3", "Spare")] {
        layout.start_rename(tile);
        assert_eq!(layout.renaming.as_ref().unwrap().name, old);
        layout.renaming.as_mut().unwrap().name = new.to_owned();
        layout.end_rename(true);
        assert_eq!(layout.name(tile), new);
    }
}

#[test]
fn the_tab_of_a_nested_group_is_deleted_with_its_views_and_comes_back_by_undo() {
    // verifies REQ_LAY_ADD_MENU, REQ_LAY_NEST, REQ_LAY_UNDO, REQ_VIS_HIST_LINK
    let mut n = nested();
    let layout = &mut n.layout;
    // the empty tab filled holds the view, a split beside it takes its name
    let plot2 = layout.add_view_into(n.empty, ViewType::Plot);
    let inner = layout.add_view_beside(plot2, Side::Right, ViewType::Distribution);
    let tab = layout.parent(plot2).unwrap();
    assert_eq!(layout.name(tab), "Plot 2");
    distribution(layout, inner).link = Some(view_id(plot2));
    let outer = layout.add_view_into(n.row, ViewType::Distribution);
    distribution(layout, outer).link = Some(view_id(plot2));

    layout.delete(tab);
    assert_eq!(children(layout, n.tabs3), [n.states]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Plot 2"));
    assert_eq!(distribution(layout, outer).link, None);

    layout.undo_delete();
    assert_eq!(children(layout, n.tabs3), [n.states, tab]);
    assert_eq!(children(layout, tab), [plot2, inner]);
    assert_eq!(distribution(layout, inner).link, Some(view_id(plot2)));
    assert_eq!(distribution(layout, outer).link, Some(view_id(plot2)));
    assert_eq!(layout.selected, Some(tab));
    assert!(layout.tree.active_tiles().contains(&plot2));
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
    // verifies REQ_LAY_NEST_SAVED
    let mut n = nested();
    n.layout.select(n.logs);
    n.layout.select(n.empty);
    let (loaded, json) = through_json(&n.layout);
    let layout = &loaded;

    let tab = named(layout, "Tab 1");
    assert_eq!(names(layout, tab), ["XY 1", "Group 1", "Group 2"]);
    let tabs2 = named(layout, "Group 1");
    assert_eq!(names(layout, tabs2), ["Plot 1", "Logs 1"]);
    assert_eq!(active(layout, tabs2), Some(named(layout, "Logs 1")));
    let row = named(layout, "Group 2");
    assert_eq!(names(layout, row), ["Table 1", "Group 3"]);
    assert_eq!(kind(layout, row), GroupKind::Horizontal);
    let tabs3 = named(layout, "Group 3");
    assert_eq!(names(layout, tabs3), ["States 1", "Tab 3"]);
    assert_eq!(active(layout, tabs3), Some(named(layout, "Tab 3")));
    let empty = named(layout, "Tab 3");
    assert!(children(layout, empty).is_empty());
    assert_eq!(kind(layout, empty), GroupKind::Vertical);
    assert_eq!(kind(layout, tab), GroupKind::Vertical);
    assert_eq!(kind(layout, tabs2), GroupKind::Tabs);
    assert_eq!(kind(layout, tabs3), GroupKind::Tabs);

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
    // verifies REQ_LAY_NEST_SAVED, REQ_LIB_COMPAT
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

/// A layout as blip 1.x saved it, each view in a tab in a tab of its own: "Speed" in one
/// named after it, "State" in one renamed "Machine"; the second top tab open.
const ONE_VIEW_TABS: &str = r#"{"name":"","kind":"Tabs","active":1,"children":[{"Group":{"name":"Speed","kind":"Vertical","children":[{"View":{"name":"Speed","kind":{"Plot":{"traces":["motor.speed_rpm"]}}}}]}},{"Group":{"name":"Main","kind":"Vertical","children":[{"View":{"name":"Log","kind":{"Logs":{}}}},{"Group":{"name":"Details","kind":"Tabs","active":0,"children":[{"Group":{"name":"Machine","kind":"Vertical","children":[{"View":{"name":"State","kind":{"States":{}}}}]}}]}}]}}]}"#;

#[test]
fn a_1x_tab_of_one_view_loads_as_the_view_in_a_tab() {
    // verifies REQ_FILE_PRESETS_V3, REQ_LAY_NEST_SAVED
    let layout = old_layout(ONE_VIEW_TABS);
    let root = root(&layout);
    let tree = "T:[Speed, V:Main[Log, T:Details[State]]]";
    assert_eq!(shape(&layout, root), tree);
    assert_eq!(active(&layout, root), Some(named(&layout, "Main")));
    // saved with the view as a tab, which loads the same
    assert!(matches!(
        saved_group(&layout).children[0],
        file::Node::View(_)
    ));
    let (loaded, json) = through_json(&layout);
    assert_eq!(through_json(&loaded).1, json);
}

#[test]
fn deletes_arrange_and_loads_leave_no_empty_group_and_no_split_of_one() {
    use GroupKind::{Horizontal, Tabs, Vertical};
    fn column(child: file::Node) -> file::Node {
        group_node("Column", Vertical, None, vec![child])
    }
    // what is done to `nested()`, or the layout loaded in its place, and the tree left
    type Action = fn(&mut Nested);
    let rows: [(Action, &str); 10] = [
        // verifies REQ_LAY_COLLAPSE, REQ_LAY_PRUNE
        (
            |n| {
                (n.layout).add_view_beside(n.logs, Side::Right, ViewType::Table);
                n.layout.delete(n.logs);
            },
            "T:[V:Tab 1[XY 1, T:Group 1[Plot 1, Table 2], H:Group 2[Table 1, T:Group 3[States 1, V:Tab 3[]]]]]",
        ),
        // verifies REQ_LAY_PRUNE
        (
            |n| {
                let table = (n.layout).add_view_beside(n.logs, Side::Right, ViewType::Table);
                n.layout.delete(n.logs);
                n.layout.delete(table);
            },
            "T:[V:Tab 1[XY 1, T:Group 1[Plot 1], H:Group 2[Table 1, T:Group 3[States 1, V:Tab 3[]]]]]",
        ),
        // verifies REQ_LAY_COLLAPSE, REQ_LAY_PRUNE
        (
            |n| {
                n.layout.delete(n.states);
                n.layout.delete(n.empty);
            },
            "T:[V:Tab 1[XY 1, T:Group 1[Plot 1, Logs 1], Table 1]]",
        ),
        // verifies REQ_LAY_COLLAPSE
        (
            |n| n.layout.delete(n.empty),
            "T:[V:Tab 1[XY 1, T:Group 1[Plot 1, Logs 1], H:Group 2[Table 1, T:Group 3[States 1]]]]",
        ),
        // verifies REQ_LAY_BARE, REQ_LAY_PRUNE
        (|n| n.layout.delete(n.tab), ""),
        // verifies REQ_LAY_NEST
        (
            |n| n.layout.set_group_kind(n.tabs2, Vertical),
            "T:[V:Tab 1[XY 1, Plot 1, Logs 1, H:Group 2[Table 1, T:Group 3[States 1, V:Tab 3[]]]]]",
        ),
        // verifies REQ_LAY_NEST
        (
            |n| n.layout.set_group_kind(n.tabs3, Horizontal),
            "T:[V:Tab 1[XY 1, T:Group 1[Plot 1, Logs 1], H:Group 2[Table 1, States 1, V:Tab 3[]]]]",
        ),
        // verifies REQ_LAY_COLLAPSE
        (
            |n| {
                let logs = view_node(ViewType::Logs, "Logs 1");
                n.layout = layout_of(group_node("Pages", Tabs, Some(0), vec![logs]));
                let root = root(&n.layout);
                n.layout.set_group_kind(root, Horizontal);
            },
            "Logs 1",
        ),
        // verifies REQ_LAY_COLLAPSE
        (
            |n| n.layout = layout_of(column(view_node(ViewType::Plot, "Plot 1"))),
            "Plot 1",
        ),
        // verifies REQ_LAY_COLLAPSE
        (
            |n| {
                let tab = column(column(view_node(ViewType::Logs, "Logs 1")));
                n.layout = layout_of(group_node("", Tabs, Some(0), vec![tab]));
            },
            "T:[Logs 1]",
        ),
    ];
    for (action, tree) in rows {
        let mut n = nested();
        action(&mut n);
        let root = n.layout.tree.root();
        assert_eq!(
            root.map_or(String::new(), |root| shape(&n.layout, root)),
            tree
        );
    }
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
        plot: n.plot,
        logs: n.logs,
        row: n.row,
        table: n.table,
        tabs3: n.tabs3,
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
    plot: TileId,
    logs: TileId,
    row: TileId,
    table: TileId,
    tabs3: TileId,
    states: TileId,
    empty: TileId,
}

fn default_builder() -> egui_kittest::HarnessBuilder {
    harness_builder(egui::vec2(800.0, 600.0))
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
    // verifies REQ_LAY_TABS
    let mut n = nested();
    let new = n.layout.add_tab_to(n.tabs3);
    assert_eq!(children(&n.layout, n.tabs3), [n.states, n.empty, new]);
    assert_new_tab(&n.layout, n.tabs3, new, "Tab 2");
    let new = n.layout.add_tab_to(n.tabs2);
    assert_eq!(children(&n.layout, n.tabs2), [n.plot, n.logs, new]);
    assert_new_tab(&n.layout, n.tabs2, new, "Tab 4");
}

#[test]
fn the_plus_of_a_nested_tab_bar_adds_a_tab_and_opens_it() {
    // verifies REQ_LAY_TABS
    let (layout, n, mut harness) = nested_harness(default_builder());
    let plus = egui_phosphor::regular::PLUS;
    button_in(&harness, plus, rect_of(&layout, n.tabs3)).click();
    harness.run();
    {
        let layout = layout.borrow();
        let new = *children(&layout, n.tabs3).last().unwrap();
        assert_eq!(children(&layout, n.tabs3).len(), 3);
        assert_new_tab(&layout, n.tabs3, new, "Tab 2");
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
    assert_eq!(layout.name(root[1]), "Tab 4");
}

#[test]
fn nested_tabs_are_opened_selected_and_renamed_by_clicks() {
    // verifies REQ_LAY_NEST, REQ_LAY_TABS
    // a tab that holds a view and one that holds a group
    for (label, group) in [("Logs 1", 2), ("Tab 3", 3)] {
        let builder = default_builder().with_step_dt(0.04);
        let (layout, n, mut harness) = nested_harness(builder);
        let (group, tab, first) = if group == 2 {
            (n.tabs2, n.logs, n.plot)
        } else {
            (n.tabs3, n.empty, n.states)
        };
        let wait = |harness: &mut Harness<'_>| {
            for _ in 0..25 {
                harness.step();
            }
        };
        // the tab, not the title of the view it opens
        let row = rect_of(&layout, group);
        let row = row.with_max_y(row.top() + TAB_BAR_HEIGHT);
        let selected_before = layout.borrow().selected;
        assert_eq!(active(&layout.borrow(), group), Some(first));
        button_in(&harness, label, row).click();
        wait(&mut harness);
        assert_eq!(active(&layout.borrow(), group), Some(tab));
        assert_eq!(layout.borrow().selected, selected_before);
        button_in(&harness, label, row).click();
        wait(&mut harness);
        assert_eq!(layout.borrow().selected, Some(tab));
        assert!(layout.borrow().renaming.is_none());
        button_in(&harness, label, row).click();
        button_in(&harness, label, row).click();
        harness.run();
        let renaming = layout.borrow().renaming.as_ref().map(|r| r.tile_id);
        assert_eq!(renaming, Some(tab));
    }
}

#[test]
fn the_cross_on_a_hovered_nested_tab_deletes_it() {
    // verifies REQ_LAY_NEST, REQ_LAY_TABS
    let (layout, n, mut harness) = nested_harness(default_builder());
    harness.get_by_label("Logs 1").hover();
    harness.run();
    harness.get_by_label(egui_phosphor::regular::X).click();
    harness.run();
    let mut layout = layout.borrow_mut();
    assert_eq!(children(&layout, n.tabs2), [n.plot]);
    assert_eq!(layout.take_deleted().as_deref(), Some("Logs 1"));
    layout.undo_delete();
    assert_eq!(children(&layout, n.tabs2), [n.plot, n.logs]);
}

#[test]
fn a_nested_tab_tells_how_to_rename_and_move_it() {
    // verifies REQ_LAY_NEST, REQ_LAY_TABS
    let (_, _, mut harness) = nested_harness(default_builder());
    let at = harness.get_by_label("Logs 1").rect().center();
    hover_tooltip(&mut harness, at);
    harness.get_by_label("Double-click to rename, drag to move, right-click for more");
}

#[test]
fn a_view_in_a_tab_shows_its_name_on_the_tab_only_and_is_renamed_there() {
    // verifies REQ_LAY_TABS
    let (layout, n, mut harness) = nested_harness(default_builder());
    // Plot 1 is a tab of Group 1, XY 1 lies in a split
    for (view, row) in [(n.plot, n.tabs2), (n.xy, n.xy)] {
        let name = layout.borrow().name(view).to_owned();
        let row = rect_of(&layout, row);
        let row = row.with_max_y(row.top() + TAB_BAR_HEIGHT);
        let shown: Vec<_> = harness.get_all_by_label(&name).collect();
        assert_eq!(shown.len(), 1, "{name}");
        assert!(row.contains(shown[0].rect().center()), "{name}");
        layout.borrow_mut().start_rename(view);
        harness.run();
        let field = harness.get_by_label("Name").rect();
        assert!(row.contains(field.center()), "{name}: {field:?} in {row:?}");
        layout.borrow_mut().end_rename(false);
        harness.run();
    }
    // the menu of each view shown stays in its title row
    let menus = harness.get_all_by_label(egui_phosphor::regular::DOTS_THREE);
    assert_eq!(menus.count(), 4);
}

#[test]
fn a_group_of_tabs_in_a_tab_is_inset_below_the_tab_bar_around_it() {
    // verifies REQ_LAY_CARD
    let tabs = || {
        let plot = view_node(ViewType::Plot, "Plot 1");
        group_node("Tabs", GroupKind::Tabs, Some(0), vec![plot])
    };
    // the tab of the view and the menu in its title row, in a tab of the root, which
    // draws no frame
    let shown = |node| {
        let root = group_node("Root", GroupKind::Tabs, Some(0), vec![node]);
        let layout = Rc::new(RefCell::new(layout_of(root)));
        let mut harness = center_harness(layout);
        harness.run();
        let menu = harness.get_by_label(egui_phosphor::regular::DOTS_THREE);
        (harness.get_by_label("Plot 1").rect(), menu.rect())
    };
    let (tab, menu) = shown(tabs());
    let outer = group_node("Outer", GroupKind::Tabs, Some(0), vec![tabs()]);
    let (inner_tab, inner_menu) = shown(outer);
    let gap = theme::GAP_SMALL;
    assert_eq!(
        inner_tab.min - tab.min,
        egui::vec2(gap, TAB_BAR_HEIGHT + gap)
    );
    assert_eq!(menu.right() - inner_menu.right(), gap);
}

#[test]
fn the_frame_of_a_group_of_tabs_encloses_its_tab_bar_and_what_its_open_tab_holds() {
    let nested = nested_saved().expect("a layout");
    let gap = theme::GAP_SMALL;
    for (node, framed) in [
        // verifies REQ_LAY_CARD
        (
            group_node("Root", GroupKind::Tabs, Some(0), vec![nested.clone()]),
            true,
        ),
        // verifies REQ_LAY_CARD
        (nested, false),
    ] {
        let layout = Rc::new(RefCell::new(layout_of(node)));
        let mut harness = center_harness_with(layout.clone(), default_builder());
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        let rects = crate::widgets::testing::painted_rects(&harness.output().shapes);
        // the group of tabs that holds Tab 1, a group, is framed unless it is the root;
        // the others hold a view each and are cards
        let tab = named(&layout.borrow(), "Tab 1");
        let group = layout.borrow().parent(tab).expect("a group of tabs");
        let group = rect_of(&layout, group);
        let outline = egui::Stroke::new(1.0, tokens.border_strong);
        let frames: Vec<_> = (rects.iter())
            .filter(|shape| shape.stroke == outline)
            .map(|shape| shape.rect)
            .collect();
        let bar = group.with_max_y(group.top() + TAB_BAR_HEIGHT);
        let tab = harness.get_by_label("Tab 1").rect();
        assert!(bar.contains_rect(tab), "{tab:?} in {bar:?}");
        // the cards of the views of the open tab fill the group below the bar, inset in
        // a frame
        let content = if framed {
            assert_eq!(frames, [group]);
            group.shrink(gap)
        } else {
            assert_eq!(frames, []);
            group
        };
        let content = content.with_min_y(bar.bottom() + gap);
        let cards = ["XY 1", "Plot 1", "Table 1", "States 1"].map(|view| {
            let center = rect_of(&layout, named(&layout.borrow(), view)).center();
            (rects.iter())
                .find(|shape| shape.fill == tokens.card && shape.rect.contains(center))
                .expect("the card of a view")
                .rect
        });
        for card in cards {
            assert!(content.contains_rect(card), "{card:?} in {content:?}");
        }
        let all = cards
            .into_iter()
            .fold(egui::Rect::NOTHING, egui::Rect::union);
        assert_eq!(all, content, "framed: {framed}");
    }
}

#[test]
fn empty_group_from_the_menu_adds_a_tab_group_with_one_empty_tab() {
    // verifies REQ_LAY_ADD_MENU, REQ_LAY_NEST
    let check = |n: &Nested, new: TileId, group_name: &str| {
        let g = n.layout.parent(new).unwrap();
        assert_eq!(kind(&n.layout, g), GroupKind::Tabs);
        assert_eq!(n.layout.name(g), group_name);
        assert_eq!(children(&n.layout, g), [new]);
        assert_eq!(n.layout.name(new), "Tab 2");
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
    // the tab keeps the name of its view
    assert_eq!(n.layout.name(v), "States 1");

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
fn add_right_and_below_on_a_tab_go_beside_its_content_inside_the_tab() {
    // verifies REQ_LAY_ADD_MENU, REQ_LAY_NEST
    // a tab that holds a view: a split in the tab, named after the view, which then takes
    // more along its direction, and across it moves down a level
    let mut n = nested();
    let l = &mut n.layout;
    l.add_view_beside(n.logs, Side::Right, ViewType::Table);
    let tab = l.parent(n.logs).unwrap();
    assert_eq!(
        shape(l, n.tabs2),
        "T:Group 1[Plot 1, H:Logs 1[Logs 1, Table 2]]"
    );
    l.add_view_beside(tab, Side::Right, ViewType::Plot);
    l.add_empty_group_beside(tab, Side::Bottom);
    assert_eq!(
        shape(l, tab),
        "V:Logs 1[H:Group 5[Logs 1, Table 2, Plot 2], T:Group 4[V:Tab 2[]]]"
    );

    // a tab that holds a group, of the outermost group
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
    // verifies REQ_LAY_ADD_MENU, REQ_LAY_NEST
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

    harness.get_by_label("Logs 1").click_secondary();
    harness.run();
    harness.get_by_label_contains("Add right").hover();
    harness.run();
    harness.get_by_label_contains("Empty group").click();
    harness.run();
    {
        let layout = layout.borrow();
        let tab = layout.parent(n.logs).unwrap();
        assert_eq!(children(&layout, n.tabs2), [n.plot, tab]);
        assert_eq!(kind(&layout, tab), GroupKind::Horizontal);
        let g = children(&layout, tab)[1];
        assert_eq!(children(&layout, tab), [n.logs, g]);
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

/// A point in the empty part of the tab row of `group`, left of its right end.
fn empty_row_of(layout: &Rc<RefCell<Layout>>, group: TileId) -> egui::Pos2 {
    let rect = rect_of(layout, group);
    egui::pos2(rect.right() - 20.0, rect.top() + 14.0)
}

#[test]
fn the_empty_part_of_a_tab_row_drags_nothing_and_has_no_menu() {
    // verifies REQ_LAY_NEST, REQ_LAY_NEST_ROW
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
    drag(&mut harness, from, rect_of(&layout, n.table).center());
    {
        let layout = layout.borrow();
        assert_eq!(children(&layout, n.tab), [n.xy, n.tabs2, n.row]);
        assert_eq!(children(&layout, n.tabs2), [n.plot, n.logs]);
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

/// Drags the view `view` by its title bar, right of its title, to `to`.
fn drag_view(
    layout: &Rc<RefCell<Layout>>,
    harness: &mut Harness<'static>,
    view: TileId,
    to: egui::Pos2,
) {
    let rect = rect_of(layout, view);
    let from = egui::pos2(rect.center().x, rect.top() + TITLE_BAR_HEIGHT / 2.0);
    drag(harness, from, to);
}

/// Drags the pointer from `from` to `to` as `drag` does, up to the drop.
fn drag_over(harness: &mut Harness<'static>, from: egui::Pos2, to: egui::Pos2) {
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    for step in 1..=5 {
        harness.hover_at(from + (to - from) * step as f32 / 5.0);
        harness.run();
    }
}

/// The middle of the left or right half of `rect`, a drop zone of a view.
fn half(rect: egui::Rect, right: bool) -> egui::Pos2 {
    let quarter = rect.width() / 4.0;
    rect.center() + egui::vec2(if right { quarter } else { -quarter }, 0.0)
}

#[test]
fn a_view_dragged_by_its_title_bar_onto_a_side_of_another_lands_there_selected() {
    // verifies REQ_LAY_DRAG, REQ_LAY_DROP_ZONES, REQ_LAY_UNDO
    let mut n = nested();
    n.layout.delete(n.logs);
    let (row, table, xy, tabs3) = (n.row, n.table, n.xy, n.tabs3);
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let to = half(rect_of(&layout, table), true);
    drag_view(&layout, &mut harness, xy, to);
    let layout = layout.borrow();
    assert_eq!(children(&layout, row), [table, xy, tabs3]);
    assert_eq!(layout.selected, Some(xy));
    assert!(!layout.can_undo_delete());
}

#[test]
fn a_view_dragged_by_its_title_onto_the_middle_of_another_makes_a_group_of_tabs() {
    // verifies REQ_LAY_DROP_ZONES, REQ_LAY_TABS
    let (layout, n, mut harness) = nested_harness(default_builder());
    let from = harness.get_by_label("XY 1").rect().center();
    drag(&mut harness, from, rect_of(&layout, n.table).center());
    let layout = layout.borrow();
    let group = layout.parent(n.table).unwrap();
    assert_eq!(shape(&layout, group), "T:Group 4[Table 1, XY 1]");
    assert_eq!(active(&layout, group), Some(n.xy));
}

#[test]
fn a_nested_tab_dragged_onto_the_outermost_tab_bar_becomes_a_tab_there() {
    // verifies REQ_LAY_DRAG, REQ_LAY_DROP_TABBAR
    let (layout, n, mut harness) = nested_harness(default_builder());
    let root = root(&layout.borrow());
    let from = button_in(&harness, "Logs 1", rect_of(&layout, n.tabs2)).rect();
    let last = button_in(&harness, "Tab 1", rect_of(&layout, root)).rect();
    let after_last = last.right_center() + egui::vec2(last.width() / 2.0, 0.0);
    drag(&mut harness, from.center(), after_last);
    let layout = layout.borrow();
    assert_eq!(children(&layout, root), [n.tab, n.logs]);
    assert_eq!(names(&layout, root), ["Tab 1", "Logs 1"]);
    assert_eq!(layout.selected, Some(n.logs));
}

#[test]
fn a_dragged_tab_moves_with_its_views_and_is_selected_unless_it_merges() {
    // verifies REQ_LAY_DRAG, REQ_LAY_NEST
    for merges in [false, true] {
        let (layout, n, mut harness) = nested_harness(default_builder());
        let new = (layout.borrow_mut()).add_view_beside(n.states, Side::Bottom, ViewType::Table);
        harness.run();
        // the tab "States 1" now holds a Vertical group of States 1 and the new view
        let tab = layout.borrow().parent(n.states).unwrap();
        let root = root(&layout.borrow());
        let row = rect_of(&layout, n.tabs3);
        let row = row.with_max_y(row.top() + TAB_BAR_HEIGHT);
        let from = button_in(&harness, "States 1", row).rect().center();
        let to = if merges {
            // the bottom of XY 1, in the Vertical group "Tab 1"
            let xy = rect_of(&layout, n.xy);
            xy.center() + egui::vec2(0.0, xy.height() / 4.0)
        } else {
            let last = button_in(&harness, "Tab 1", rect_of(&layout, root)).rect();
            last.right_center() + egui::vec2(last.width() / 2.0, 0.0)
        };
        drag(&mut harness, from, to);
        let layout = layout.borrow();
        if merges {
            let after = [n.xy, n.states, new, n.tabs2, n.row];
            assert_eq!(children(&layout, n.tab), after);
            assert_eq!(layout.selected, None);
        } else {
            assert_eq!(children(&layout, root), [n.tab, tab]);
            assert_eq!(children(&layout, tab), [n.states, new]);
            assert_eq!(layout.selected, Some(tab));
        }
    }
}

#[test]
fn the_outline_of_a_drop_lies_in_a_frame_only_for_a_drop_into_it() {
    // a group of tabs framed around a group, beside a view
    let held = vec![
        view_node(ViewType::Plot, "Plot 1"),
        view_node(ViewType::Table, "Table 1"),
    ];
    let framed = group_node(
        "Framed",
        GroupKind::Tabs,
        Some(0),
        vec![group_node("Tab 2", GroupKind::Vertical, None, held)],
    );
    let logs = view_node(ViewType::Logs, "Logs 1");
    let row = group_node("Tab 1", GroupKind::Horizontal, None, vec![framed, logs]);
    let root = group_node("Root", GroupKind::Tabs, Some(0), vec![row]);
    for into in [
        // verifies REQ_LAY_DROP_ZONES
        false, // the bottom of the frame: a new group wraps it
        // verifies REQ_LAY_DROP_ZONES
        true, // the right of Plot 1, laid out at the width of the frame
    ] {
        let layout = Rc::new(RefCell::new(layout_of(root.clone())));
        let mut harness = center_harness(layout.clone());
        harness.run();
        let rect = |name| rect_of(&layout, named(&layout.borrow(), name));
        let frame = rect("Framed");
        let (to, outline) = if into {
            let gap = theme::GAP_SMALL;
            let content = (frame.shrink(gap)).with_min_y(frame.top() + TAB_BAR_HEIGHT + gap);
            let plot = rect("Plot 1");
            let right = plot.split_left_right_at_fraction(0.5).1;
            (half(plot, true), right.intersect(content))
        } else {
            let bottom = frame.split_top_bottom_at_fraction(0.5).1;
            (bottom.center(), bottom)
        };
        let logs = rect("Logs 1");
        let from = egui::pos2(logs.center().x, logs.top() + TITLE_BAR_HEIGHT / 2.0);
        drag_over(&mut harness, from, to);
        let stroke = theme::drop_stroke(&harness.ctx.global_style().visuals, 1.0);
        let rects = crate::widgets::testing::painted_rects(&harness.output().shapes);
        let drops: Vec<_> = (rects.iter())
            .filter(|shape| shape.stroke == stroke)
            .map(|shape| (shape.rect, shape.fill))
            .collect();
        let fill = stroke.color.gamma_multiply(0.15);
        assert_eq!(drops, [(outline, fill)], "into: {into}, frame: {frame:?}");
    }
}

#[test]
fn a_view_that_is_the_whole_layout_is_not_dragged() {
    // verifies REQ_LAY_DRAG
    let layout = Rc::new(RefCell::new(layout_of(view_node(ViewType::Plot, "Plot 1"))));
    let mut harness = center_harness(layout.clone());
    harness.run();
    let rect = rect_of(&layout, root(&layout.borrow()));
    let from = egui::pos2(rect.center().x, rect.top() + TITLE_BAR_HEIGHT / 2.0);
    drag_over(&mut harness, from, half(rect, true));
    assert_eq!(layout.borrow().tree.dragged_id(&harness.ctx), None);
}

#[test]
fn a_split_made_by_a_drop_in_a_tab_keeps_the_name_of_the_view_it_held() {
    // verifies REQ_LAY_DROP_ZONES
    for (right, after) in [
        (false, "T:Group 1[H:Plot 1[Table 1, Plot 1], Logs 1]"),
        (true, "T:Group 1[H:Plot 1[Plot 1, Table 1], Logs 1]"),
    ] {
        let (layout, n, mut harness) = nested_harness(default_builder());
        let to = half(rect_of(&layout, n.plot), right);
        drag_view(&layout, &mut harness, n.table, to);
        assert_eq!(shape(&layout.borrow(), n.tabs2), after);
    }
}

#[test]
fn a_view_dropped_onto_an_empty_tab_fills_it() {
    // verifies REQ_LAY_DROP_TABBAR
    // where egui_tiles adds a tab beside it, puts it in a group of tabs, below or beside it
    let middle = |rect: egui::Rect| rect.center();
    let tabs = |rect: egui::Rect| rect.center() + egui::vec2(0.0, TAB_BAR_HEIGHT / 2.0);
    let bottom = |rect: egui::Rect| rect.center() + egui::vec2(0.0, rect.height() / 4.0);
    let sides: [fn(egui::Rect) -> egui::Pos2; 5] = [
        middle,
        tabs,
        bottom,
        |rect| half(rect, false),
        |rect| half(rect, true),
    ];
    for side in sides {
        let mut layout = Layout::default();
        layout.add_view(ViewType::Plot);
        let plot = root(&layout);
        let tab = layout.add_empty_group_beside(plot, Side::Right);
        let layout = Rc::new(RefCell::new(layout));
        let mut harness = center_harness(layout.clone());
        harness.run();
        let to = side(rect_of(&layout, tab));
        drag_view(&layout, &mut harness, plot, to);
        let layout = layout.borrow();
        assert_eq!(shape(&layout, root(&layout)), "T:Group 1[Plot 1]");
        assert_eq!(layout.selected, Some(plot));
    }
}

/// The tab of a new layout, empty, shown in a harness of `size`.
fn empty_tab_harness(size: egui::Vec2) -> (Rc<RefCell<Layout>>, Harness<'static>) {
    let (mut layout, _, _, _) = default_layout();
    add_tab(&mut layout);
    let layout = Rc::new(RefCell::new(layout));
    // in a larger screen, so that the menu of the smallest picker fits on it
    let builder =
        harness_builder(egui::vec2(800.0, 600.0)).with_size(size + egui::vec2(0.0, 300.0));
    let mut harness = center_harness_in(layout.clone(), builder, Some(size));
    harness.run();
    (layout, harness)
}

/// Asserts that the last tab of `group` is a Heatmap, an empty tab filled, and that it
/// is selected.
fn assert_holds_a_heatmap(layout: &Layout, group: TileId) {
    let view = *children(layout, group).last().unwrap();
    assert_eq!(layout.view(view).unwrap().view_type(), ViewType::Heatmap);
    assert_eq!(layout.selected, Some(view));
}

#[test]
fn a_small_empty_tab_shows_the_view_types_as_icons() {
    // verifies REQ_LAY_EMPTY, REQ_LAY_PICKER_SMALL
    let (layout, mut harness) = empty_tab_harness(egui::vec2(300.0, 160.0));
    assert!(harness.query_by_label("Heatmap").is_none());
    let icon = ViewType::Heatmap.icon();
    let at = harness.get_by_label(icon).rect().center();
    hover_tooltip(&mut harness, at);
    harness.get_by_label("Heatmap");
    harness.get_by_label(icon).click();
    harness.run();
    let layout = layout.borrow();
    assert_holds_a_heatmap(&layout, root(&layout));
}

#[test]
fn a_tiny_empty_tab_shows_the_view_types_in_a_menu() {
    // verifies REQ_LAY_EMPTY, REQ_LAY_PICKER_SMALL
    let (layout, mut harness) = empty_tab_harness(egui::vec2(300.0, 80.0));
    for view_type in ViewType::all() {
        assert!(harness.query_by_label(view_type.icon()).is_none());
    }
    harness.get_by_label_contains("Add a view").click();
    harness.run();
    harness.get_by_label_contains("Heatmap").click();
    harness.run();
    let layout = layout.borrow();
    assert_holds_a_heatmap(&layout, root(&layout));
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
    // verifies REQ_LAY_EMPTY, REQ_LAY_NEST, REQ_LAY_PICKER_SMALL
    let mut n = nested();
    n.layout.select(n.empty);
    let (tabs3, empty) = (n.tabs3, n.empty);
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    click_the_heatmap_icon_in(&layout, &mut harness, tabs3, empty);
    assert_holds_a_heatmap(&layout.borrow(), tabs3);

    // the new tab of a group at depth 2
    let mut n = nested();
    let new = n.layout.add_tab_to(n.tabs2);
    let tabs2 = n.tabs2;
    let layout = Rc::new(RefCell::new(n.layout));
    let mut harness = center_harness(layout.clone());
    harness.run();
    click_the_heatmap_icon_in(&layout, &mut harness, tabs2, new);
    assert_holds_a_heatmap(&layout.borrow(), tabs2);
}

#[test]
fn an_empty_nested_tab_stays_until_filled_or_deleted() {
    // verifies REQ_LAY_EMPTY, REQ_LAY_NEST, REQ_LAY_PRUNE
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
        layout.tree.move_tile_to_container(n.logs, n.tab, 0, true);
        layout.tidy();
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
    // verifies REQ_LAY_EMPTY, REQ_LAY_TABS
    let (layout, n, mut harness) = nested_harness(default_builder());
    let plus = egui_phosphor::regular::PLUS;
    button_in(&harness, plus, rect_of(&layout, n.tabs2)).click();
    harness.run();
    let new = *children(&layout.borrow(), n.tabs2).last().unwrap();
    click_the_heatmap_icon_in(&layout, &mut harness, n.tabs2, new);
    assert_holds_a_heatmap(&layout.borrow(), n.tabs2);
}
