use super::*;
use crate::store::MemoryStore;
use crate::store::numbers::DisplayFormat;
use crate::widgets::testing::harness_builder;
use crate::widgets::view::plot::Interpolation;
use crate::widgets::view::{ViewKind, ViewType};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// A harness showing the properties panel of a layout with a plot and a log view,
/// with what `selected` picks from its tab and the views in it selected.
fn harness(selected: impl FnOnce(TileId, &[TileId]) -> TileId) -> Harness<'static, Layout> {
    harness_with(MemoryStore::default(), selected)
}

/// A harness as by [`harness`] showing the traces of `model`.
fn harness_with(
    model: MemoryStore,
    selected: impl FnOnce(TileId, &[TileId]) -> TileId,
) -> Harness<'static, Layout> {
    let mut layout = Layout::with_plot_and_logs();
    let tab = layout
        .container(super::super::tests::root(&layout))
        .unwrap()
        .children_vec()[0];
    let views = layout.container(tab).unwrap().children_vec();
    layout.select(selected(tab, &views));
    harness_of(layout, model)
}

/// A harness showing the properties panel of `layout`, with what is selected in it.
fn harness_of(layout: Layout, model: MemoryStore) -> Harness<'static, Layout> {
    harness_builder(egui::vec2(300.0, 800.0)).build_ui_state(
        move |ui, layout: &mut Layout| {
            let connected = Default::default();
            let context = PropertiesContext {
                store: &model,
                connected: &connected,
                plots: &crate::widgets::view::NO_PLOTS,
            };
            layout.properties_ui(ui, &context);
        },
        layout,
    )
}

#[test]
fn properties_of_the_selected_view_are_changed() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut harness = harness(|_, views| views[0]);
    harness.run();
    harness.get_by_label("Step").click();
    harness.run();
    let layout = harness.state();
    let view = layout.selected.and_then(|id| layout.view(id)).unwrap();
    let ViewKind::Plot(plot) = &view.kind else {
        panic!("the plot is not selected");
    };
    assert_eq!(plot.interpolation, Interpolation::Step);
}

/// The plot selected in `harness`.
fn selected_plot(harness: &Harness<'_, Layout>) -> crate::widgets::view::plot::Plot {
    let layout = harness.state();
    match &layout.selected.and_then(|id| layout.view(id)).unwrap().kind {
        ViewKind::Plot(plot) => plot.clone(),
        _ => panic!("the plot is not selected"),
    }
}

#[test]
fn stats_are_added_and_removed_in_the_properties() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    use crate::widgets::view::stats::Stat;

    let mut harness = harness(|_, views| views[0]);
    harness.run();
    // without traces there is nothing to measure
    assert!(harness.query_by_label_contains("Add stat").is_none());
    let Some(ViewKind::Plot(plot)) = harness.state_mut().selected_view_mut().map(|v| &mut v.kind)
    else {
        panic!("the plot is not selected");
    };
    plot.traces.extend(["a".to_owned(), "b".to_owned()]);
    harness.run();
    let first = "a";
    harness.get_by_label_contains("Add stat").click();
    harness.run();
    harness.get_by_label_contains("Add stat").click();
    harness.run();
    let stats = selected_plot(&harness).stats;
    let added: Vec<_> = stats.iter().map(|m| (m.trace.as_str(), m.stat)).collect();
    assert_eq!(added, [(first, Stat::Mean), (first, Stat::Rms)]);
    harness
        .get_all_by_label(egui_phosphor::regular::MINUS)
        .next()
        .unwrap()
        .click();
    harness.run();
    let stats = selected_plot(&harness).stats;
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].stat, Stat::Rms);
}

#[test]
fn number_fields_keep_partial_numbers_and_are_auto_when_empty() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut harness = harness(|_, views| views[0]);
    harness.run();
    // the fields are the name, the y axis min, max and label
    fn min<'a>(harness: &'a Harness<'_, Layout>) -> egui_kittest::Node<'a> {
        let mut fields = harness.get_all_by_role(egui::accesskit::Role::TextInput);
        fields.nth(1).unwrap()
    }
    min(&harness).focus();
    min(&harness).type_text("-");
    harness.run();
    assert_eq!(selected_plot(&harness).y_min, None);
    min(&harness).type_text("2");
    harness.run();
    assert_eq!(selected_plot(&harness).y_min, Some(-2.0));
    for _ in 0..2 {
        harness.key_press(egui::Key::Backspace);
        harness.run();
    }
    assert_eq!(selected_plot(&harness).y_min, None);
}

#[test]
fn numbers_take_a_format_and_other_traces_do_not() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut model = MemoryStore::default();
    for (path, value) in [
        ("motor/errors", proto::Data::Uint(3)),
        ("motor/state", proto::Data::from("on")),
    ] {
        model.traces.append(&proto::Sample {
            timestamp: 0,
            path: path.to_owned(),
            value,
        });
    }
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "motor/errors".into(),
        unit: "count".into(),
        ..Default::default()
    });
    let mut harness = harness_with(model, |_, views| views[0]);
    let view = harness.state_mut().selected_view_mut().unwrap();
    let selection = view.selection_mut().unwrap().paths;
    selection.insert("motor/errors".to_owned());
    selection.insert("motor/state".to_owned());
    harness.run();
    harness.get_by_label("count");
    // a format for the number, a disabled one for the string
    let format = |disabled: bool| {
        move |node: &egui_kittest::kittest::AccessKitNode<'_>| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some("Default")
                && node.is_disabled() == disabled
        }
    };
    assert_eq!(harness.get_all_by(format(true)).count(), 1);
    harness.get_by(format(false)).click();
    harness.run();
    harness.get_by_label("Hex").click();
    harness.run();
    let view = harness.state_mut().selected_view_mut().unwrap();
    assert_eq!(view.formats.of("motor/errors"), DisplayFormat::Hex);
}

#[test]
fn floats_are_not_offered_hex_or_binary() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut model = MemoryStore::default();
    model.traces.append(&proto::Sample {
        timestamp: 0,
        path: "motor/speed".to_owned(),
        value: proto::Data::Float(1.5),
    });
    let mut harness = harness_with(model, |_, views| views[0]);
    let view = harness.state_mut().selected_view_mut().unwrap();
    view.selection_mut()
        .unwrap()
        .paths
        .insert("motor/speed".to_owned());
    harness.run();
    harness
        .get_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some("Default")
        })
        .click();
    harness.run();
    harness.get_by_label("Scientific");
    assert!(harness.query_by_label("Hex").is_none());
    assert!(harness.query_by_label("Binary").is_none());
}

#[test]
fn groups_are_renamed_while_typing_but_not_to_blank_names() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut harness = harness(|tab, _| tab);
    harness.run();
    let tab = harness.state().selected.unwrap();
    let name = harness.state().name(tab).to_owned();
    let field = harness.get_by_role(egui::accesskit::Role::TextInput);
    field.focus();
    field.type_text(" x");
    harness.run();
    assert_eq!(harness.state().name(tab), format!("{name} x"));
    for _ in 0..name.len() + 2 {
        harness.key_press(egui::Key::Backspace);
        harness.run();
    }
    assert_eq!(harness.state().name(tab), &name[..1]);
}

#[test]
fn a_blank_name_shows_the_name_kept_and_comes_back_on_leaving_the_field() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut harness = harness(|_, views| views[0]);
    harness.run();
    let plot = harness.state().selected.unwrap();
    // the name field comes first
    let name_field = |harness: &Harness<'_, Layout>| {
        let mut fields = harness.get_all_by_role(egui::accesskit::Role::TextInput);
        fields.next().unwrap().value()
    };
    let field = harness.get_all_by_role(egui::accesskit::Role::TextInput);
    field.into_iter().next().unwrap().focus();
    harness.run();
    // the view is renamed while typing, down to "P"
    for _ in 0.."Plot 1".len() {
        harness.key_press(egui::Key::Backspace);
        harness.run();
    }
    assert_eq!(name_field(&harness).as_deref(), Some(""));
    // the view keeps its last name, which egui shows as the hint of the field but does
    // not tell screen readers
    assert_eq!(harness.state().view(plot).unwrap().name, "P");
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert_eq!(name_field(&harness).as_deref(), Some("P"));
}

#[test]
fn groups_are_arranged_by_a_choice_of_three() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let mut harness = harness(|tab, _| tab);
    harness.run();
    let tab = harness.state().selected.unwrap();
    harness.get_by_label("Horizontal").click();
    harness.run();
    let layout = harness.state();
    assert_eq!(
        GroupKind::of(layout.container(tab).unwrap()),
        GroupKind::Horizontal
    );
    harness.get_by_label("Tabs").click();
    harness.run();
    let layout = harness.state();
    assert_eq!(
        GroupKind::of(layout.container(tab).unwrap()),
        GroupKind::Tabs
    );
}

#[test]
fn arranging_views_as_tabs_puts_each_in_a_tab_named_after_it() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    use crate::workbench::layout::tests::assert_tab_of;

    let mut harness = harness(|tab, _| tab);
    let layout = harness.state_mut();
    let tab = layout.selected.unwrap();
    layout.add_view_into(tab, ViewType::Table);
    let views = layout.container(tab).unwrap().children_vec();
    layout.select(tab);
    harness.run();
    harness.get_by_label("Tabs").click();
    harness.run();
    let layout = harness.state();
    let tabs = layout.container(tab).unwrap().children_vec();
    assert_eq!(tabs.len(), 3);
    for (&tab, &view) in tabs.iter().zip(&views) {
        assert_tab_of(layout, tab, view);
    }

    // tabs that are groups stay as they are
    harness.get_by_label("Vertical").click();
    harness.run();
    harness.get_by_label("Tabs").click();
    harness.run();
    let layout = harness.state();
    assert_eq!(layout.container(tab).unwrap().children_vec(), tabs);
    for (&tab, &view) in tabs.iter().zip(&views) {
        assert_tab_of(layout, tab, view);
    }
}

#[test]
fn a_long_name_is_cut_off_before_the_kind() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    let long = "A view with a name far too long for the properties panel";
    let mut harness = harness(|_, views| views[0]);
    let plot = harness.state().selected.unwrap();
    harness.state_mut().set_name(plot, long.to_owned());
    harness.run();
    let chip = harness.get_by_label("Plot").rect();
    let name = harness.get_by_label_contains("A view with").rect();
    assert!(name.right() < chip.left(), "{name:?} {chip:?}");
}

#[test]
fn nested_groups_are_arranged_and_named_in_the_properties() {
    // verifies REQ_LAY_NEST, REQ_LAY_PROPS
    use crate::workbench::layout::tests::nested;

    for depth in [2, 3] {
        let mut n = nested();
        let group = if depth == 2 { n.row } else { n.tabs3 };
        n.layout.select(group);
        let mut harness = harness_of(n.layout, MemoryStore::default());
        harness.run();
        harness.get_by_label("Vertical").click();
        harness.run();
        let layout = harness.state();
        assert_eq!(
            GroupKind::of(layout.container(group).unwrap()),
            GroupKind::Vertical
        );

        // the name field comes first
        let field = harness.get_all_by_role(egui::accesskit::Role::TextInput);
        field.into_iter().next().unwrap().focus();
        harness.run();
        for _ in 0.."Group 2".len() {
            harness.key_press(egui::Key::Backspace);
            harness.run();
        }
        let field = harness.get_all_by_role(egui::accesskit::Role::TextInput);
        field.into_iter().next().unwrap().type_text("Motor");
        harness.run();
        assert_eq!(harness.state().name(group), "Motor");
    }
}
