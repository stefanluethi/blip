use super::*;
use crate::store::MemoryStore;
use crate::store::testing::{action, append, frame, receive, record, sample};
use crate::store::traces::Samples;
use crate::widgets::testing::{click, harness_builder, hover_tooltip};
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

/// What is picked for a view picking `picks` as `paths`, without wildcards.
fn selection(paths: &mut BTreeSet<String>, picks: impl Into<Picks>) -> ViewSelection<'_> {
    // a wildcard is never set by these tests, so leaking an empty set is fine
    ViewSelection {
        paths,
        wildcards: Box::leak(Box::default()),
        picks: picks.into(),
    }
}

/// The filter of the tree with `search` in `scope`.
fn filter(search: &str, scope: Scope) -> TreeFilter<'_> {
    TreeFilter { search, scope }
}

/// The names of the children of `tree`.
fn keys<'a>(tree: &TraceTree<'a>) -> Vec<&'a str> {
    tree.children.keys().copied().collect()
}

#[test]
fn wildcard_folders_are_marked_and_tell_their_state() {
    // verifies REQ_SEL_MARKS
    let mut model = MemoryStore::default();
    add_trace(&mut model, "motor/rpm");
    add_trace(&mut model, "imu/x");
    let mut harness = pick_harness(model, ViewType::Plot.into());
    assert!(harness.query_by_label(WILDCARD_MARK).is_none());
    let at = harness.get_by_label("motor").rect().center();
    hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label_contains("Check to also show traces added later")
            .is_some()
    );
    harness.get_by_label("motor").click();
    harness.run();
    assert_eq!(harness.state().2, set(&["/motor"]));
    // only the wildcard folder is marked
    assert_eq!(harness.query_all_by_label(WILDCARD_MARK).count(), 1);
    harness.get_by_label("imu").hover();
    harness.run();
    let at = harness.get_by_label("motor").rect().center();
    hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label_contains("Also shows traces added here later")
            .is_some()
    );
}

#[test]
fn branches_and_wildcards_below_others_are_known() {
    // verifies REQ_SEL_MARKS
    let mut paths = BTreeSet::new();
    let mut wildcards = set(&["/motor"]);
    let selection = Selection {
        paths: &mut paths,
        apart: &BTreeSet::new(),
        wildcards: &mut wildcards,
        picks: ViewType::Plot.into(),
        narrowed: false,
        colored: &[],
        editable: true,
        browsing: false,
    };
    assert!(selection.is_wildcard("/motor"));
    assert!(selection.is_wildcard("/motor/left"));
    assert!(!selection.is_wildcard("/motors"));
    assert_eq!(branch_path("/imu/.acc"), "imu.acc");
}

#[test]
fn one_trace_views_pick_with_radio_buttons() {
    // verifies REQ_SEL_MARKS
    let mut model = MemoryStore::default();
    add_array(&mut model, "a", 3);
    add_array(&mut model, "b", 3);
    let mut harness = pick_harness(model, ViewType::Heatmap.into());
    let radios = || egui::accesskit::Role::RadioButton;
    assert_eq!(harness.query_all_by_role(radios()).count(), 2);
    assert_eq!(
        harness
            .query_all_by_role(egui::accesskit::Role::CheckBox)
            .count(),
        0
    );
    harness.get_by_label("a").click();
    harness.run();
    harness.get_by_label("b").click();
    harness.run();
    assert_eq!(harness.state().1, set(&["b"]));
}

#[test]
fn alt_click_and_the_folders_menu_open_and_close_all_below() {
    // verifies REQ_SEL_BULK
    let mut model = MemoryStore::default();
    add_trace(&mut model, "a/b/c");
    add_trace(&mut model, "a/d/e");
    let mut harness = pick_harness(model, ViewType::Plot.into());
    let shown = |harness: &egui_kittest::Harness<'_, PickState>| {
        ["b", "c", "d", "e"]
            .into_iter()
            .filter(|label| harness.query_by_label(label).is_some())
            .count()
    };
    assert_eq!(shown(&harness), 4);
    harness.get_by_label(DOTS_THREE).click();
    harness.run();
    harness.get_by_label("Collapse all").click();
    harness.run_steps(2);
    assert_eq!(shown(&harness), 0);
    // opening the top branch alone leaves the ones below closed
    harness.get_by_label("Expand").click();
    harness.run_steps(2);
    assert_eq!(shown(&harness), 2);
    // with Alt, it closes and opens all below it
    harness.get_by_label("Collapse").click();
    harness.run_steps(2);
    harness
        .get_by_label("Expand")
        .click_modifiers(egui::Modifiers::ALT);
    harness.run_steps(2);
    assert_eq!(shown(&harness), 4);
}

#[test]
fn ctrl_f_focuses_the_search() {
    // verifies REQ_SEL_KEYS
    let mut harness = tree_harness(ViewType::Plot);
    request_search_focus(&harness.ctx);
    harness.run_steps(2);
    let field = harness.get_by_role(egui::accesskit::Role::TextInput);
    assert!(field.is_focused());
    assert!(!harness.get_by_label(&scope_label("All")).is_focused());
}

#[test]
fn the_arrow_keys_move_the_focus_and_open_and_close_folders() {
    // verifies REQ_SEL_KEYS
    let mut model = MemoryStore::default();
    add_trace(&mut model, "motor/rpm");
    add_trace(&mut model, "motor/temp");
    let mut harness = pick_harness(model, ViewType::Plot.into());
    harness.get_by_label_contains("motor").focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("rpm").is_none());
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("rpm").is_some());
    // Space checks the focused row
    harness.key_press(egui::Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().1, set(&["motor/rpm", "motor/temp"]));
}

#[test]
fn trace_tree_branches_at_slashes() {
    // verifies REQ_VIS_LOG_PICK
    let traces: Vec<Trace<'_>> = ["acc/x", "acc/y", "/cpu", "acc"]
        .into_iter()
        .map(|path| Trace::leaked(path, None, Samples::Empty(0)))
        .collect();
    let tree = TraceTree::build(traces.iter().copied());
    assert_eq!(keys(&tree), ["acc", "cpu"]);
    let acc = &tree.children["acc"];
    assert_eq!(acc.trace.map(|trace| trace.path), Some("acc"));
    assert_eq!(keys(acc), ["x", "y"]);
    assert_eq!(
        acc.children["x"].trace.map(|trace| trace.path),
        Some("acc/x")
    );
    assert_eq!(
        tree.children["cpu"].trace.map(|trace| trace.path),
        Some("/cpu")
    );
}

#[test]
fn trace_tree_branches_at_record_fields() {
    // verifies REQ_VIS_LOG_PICK
    let traces = [
        Trace::leaked("sensors/imu.acc.z", Some(11), Samples::Empty(0)),
        Trace::leaked("sensors/imu.ok", Some(11), Samples::Empty(0)),
        Trace::leaked("sensors/v1.2", None, Samples::Empty(0)),
    ];
    let tree = TraceTree::build(traces.iter().copied());
    let sensors = &tree.children["sensors"];
    assert_eq!(keys(sensors), ["imu", "v1.2"]);
    let imu = &sensors.children["imu"];
    assert!(imu.is_record());
    assert!(!sensors.is_record());
    assert_eq!(keys(imu), [".acc", ".ok"]);
    assert_eq!(
        imu.children[".acc"].children[".z"]
            .trace
            .map(|trace| trace.path),
        Some("sensors/imu.acc.z")
    );
}

#[test]
fn trace_tree_paths_list_array_elements() {
    // verifies REQ_VIS_LOG_PICK
    let array = |path: &str, len| {
        let samples = Samples::Arrays {
            shape: vec![len],
            elements: Default::default(),
        };
        Trace::leaked(path, Some(3), samples)
    };
    let traces = [
        array("imu.acc", 2),
        array("imu.big", MAX_LISTED_ELEMENTS + 1),
        Trace::leaked("imu.ok", Some(3), Samples::Empty(0)),
    ];
    let tree = TraceTree::build(traces.iter().copied());
    assert_eq!(
        tree.children["imu"].paths(ViewType::Plot.into()),
        ["imu.acc[0]", "imu.acc[1]", "imu.ok"]
    );
}

#[test]
fn pruning_keeps_only_what_the_view_can_show() {
    // verifies REQ_SEL_FILTER
    let array = |path: &str, shape: Vec<usize>| {
        let samples = Samples::Arrays {
            shape,
            elements: Default::default(),
        };
        Trace::leaked(path, None, samples)
    };
    let text = Trace::leaked("motor/mode", None, Samples::Strings(Default::default()));
    let traces = [
        Trace::leaked("motor/rpm", None, Samples::Empty(0)),
        text,
        array("imu/acc", vec![3]),
        // arrays without elements have none to select
        array("imu/none", vec![0]),
        array("imu/big", vec![MAX_LISTED_ELEMENTS + 1]),
    ];
    let mut tree = TraceTree::build(traces.iter().copied());
    tree.add_actions(["reboot"].into_iter());
    tree.retain_selectable(ViewType::Plot.into());
    assert_eq!(keys(&tree), ["imu", "motor"]);
    assert_eq!(keys(&tree.children["imu"]), ["acc"]);
    assert_eq!(keys(&tree.children["motor"]), ["rpm"]);

    let mut tree = TraceTree::build(traces.iter().copied());
    tree.add_actions(["motor/rpm", "reboot"].into_iter());
    tree.retain_selectable(ViewType::Actions.into());
    assert_eq!(keys(&tree), ["motor", "reboot"]);
    let rpm = &tree.children["motor"].children["rpm"];
    assert!(rpm.trace.is_none());
    assert_eq!(rpm.action, Some("motor/rpm"));
}

#[test]
fn searches_match_each_word_ignoring_case() {
    // verifies REQ_SEL_FILTER
    assert!(matches("motor/left.Speed", ""));
    assert!(matches("motor/left.Speed", "  LEFT speed "));
    assert!(matches("motor/left.Speed", "speed motor"));
    assert!(!matches("motor/left.Speed", "right speed"));
}

#[test]
fn searching_shows_and_selects_only_the_matching_traces() {
    // verifies REQ_SEL_FILTER
    let mut model = MemoryStore::default();
    for path in ["motor/speed", "motor/current", "sensor/temp"] {
        append(&mut model.traces, 0, path, proto::Data::Uint(1));
    }
    let mut harness = tree_harness_of(model, ViewType::Plot);
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .focus();
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .type_text("MOTOR spe");
    harness.run();
    assert!(harness.query_by_label_contains("speed").is_some());
    assert!(harness.query_by_label_contains("current").is_none());
    assert!(harness.query_by_label_contains("temp").is_none());

    harness.get_by_label_contains("motor").click();
    harness.run();
    assert_eq!(
        harness.state().1,
        BTreeSet::from(["motor/speed".to_owned()])
    );

    harness.get_by_label(X).click();
    harness.run();
    assert!(harness.state().0.is_empty());
    assert!(harness.query_by_label_contains("temp").is_some());
}

#[test]
fn actions_join_the_traces_in_the_tree() {
    // verifies REQ_CTRL_VIEW
    let traces = [Trace::leaked("motor/speed", None, Samples::Empty(0))];
    let mut tree = TraceTree::build(traces.iter().copied());
    tree.add_actions(["motor/speed", "motor/stop", "reboot"].into_iter());
    let motor = &tree.children["motor"];
    let speed = &motor.children["speed"];
    assert_eq!(speed.trace.map(|trace| trace.path), Some("motor/speed"));
    assert_eq!(speed.action, Some("motor/speed"));
    assert_eq!(motor.children["stop"].action, Some("motor/stop"));
    assert_eq!(tree.children["reboot"].action, Some("reboot"));
    // only actions views show actions, and no traces
    assert_eq!(
        motor.paths(ViewType::Actions.into()),
        ["motor/speed", "motor/stop"]
    );
    assert_eq!(motor.paths(ViewType::Table.into()), ["motor/speed"]);
}

#[test]
fn logs_join_the_traces_in_the_tree() {
    // verifies REQ_VIS_LOG_PICK
    let traces = [Trace::leaked("motor/speed", None, Samples::Empty(0))];
    let mut tree = TraceTree::build(traces.iter().copied());
    tree.add_logs(["log", "motor"].into_iter());
    let motor = &tree.children["motor"];
    assert_eq!(motor.log, Some("motor"));
    assert_eq!(tree.children["log"].log, Some("log"));
    // only log views show logs, and no traces
    assert_eq!(tree.paths(ViewType::Logs.into()), ["log", "motor"]);
    assert_eq!(motor.paths(ViewType::Table.into()), ["motor/speed"]);
    tree.retain_selectable(ViewType::Logs.into());
    assert!(tree.children["motor"].children.is_empty());
}

/// A harness showing the tree of the trace "motor/rpm" and the action
/// "motor/speed" for a view of `view_type`, with the paths selected for it.
/// Measures how long showing the tree of 2000 traces in 20 branches takes per
/// frame.
#[test]
#[ignore = "a benchmark, run with `cargo test --release -p blip tree_frame -- --ignored --nocapture`"]
fn tree_frame_time() {
    // verifies REQ_VIS_LOG_PICK
    let mut model = MemoryStore::default();
    for branch in 0..20 {
        for leaf in 0..100 {
            let path = format!("node{branch}/sensor{leaf}");
            append(&mut model.traces, 0, &path, proto::Data::Float(1.0));
        }
    }
    let mut harness = harness_builder(egui::vec2(300.0, 800.0)).build_ui_state(
        move |ui, paths: &mut BTreeSet<String>| {
            let start = std::time::Instant::now();
            show(
                ui,
                &model,
                filter("", Scope::Showable),
                Some(selection(paths, ViewType::Plot)),
                &[],
                true,
            );
            ui.data_mut(|data| {
                *data.get_temp_mut_or_default::<f64>(egui::Id::unique("spent")) +=
                    start.elapsed().as_secs_f64();
            });
        },
        BTreeSet::new(),
    );
    harness.run();
    harness
        .ctx
        .data_mut(|data| data.insert_temp(egui::Id::unique("spent"), 0.0f64));
    let frames = 50;
    for _ in 0..frames {
        harness.step();
    }
    let spent: f64 = harness
        .ctx
        .data(|data| data.get_temp(egui::Id::unique("spent")))
        .unwrap();
    println!("{:.3} ms per frame", spent / f64::from(frames) * 1.0e3);
}

/// Adds the action "motor/speed" to `model`.
fn add_action(model: &mut MemoryStore) {
    model.actions.set("a", vec![action("motor/speed", vec![])]);
}

/// A harness showing the search field and the tree of `model` for a view of
/// `view_type`.
fn tree_harness_of(
    model: MemoryStore,
    view_type: ViewType,
) -> Harness<'static, (String, BTreeSet<String>)> {
    let mut harness = harness_builder(egui::vec2(300.0, 400.0)).build_ui_state(
        move |ui, (search, paths): &mut (String, BTreeSet<String>)| {
            search_ui(ui, search, &mut Scope::All, Some("Motor speed"));
            show(
                ui,
                &model,
                filter(search, Scope::All),
                Some(selection(paths, view_type)),
                &[],
                true,
            );
        },
        (String::new(), BTreeSet::new()),
    );
    harness.run();
    harness
}

/// A tree with the described trace "motor/rpm" and the action "motor/speed".
fn tree_harness(view_type: ViewType) -> Harness<'static, (String, BTreeSet<String>)> {
    let mut model = MemoryStore::default();
    append(&mut model.traces, 0, "motor/rpm", proto::Data::Uint(1));
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "motor/rpm".to_owned(),
        description: "Speed of the shaft".to_owned(),
        ..Default::default()
    });
    add_action(&mut model);
    tree_harness_of(model, view_type)
}

#[test]
fn a_path_of_thousands_of_levels_shows_in_the_tree() {
    // verifies REQ_SEL_DEEP
    let levels = |separator: &str| vec!["a"; 20_000].join(separator);
    let path = format!("deep/{}", levels("/"));
    let mut model = MemoryStore::default();
    append(&mut model.traces, 0, &path, proto::Data::Uint(1));
    let fields = vec![(levels("."), proto::Data::Uint(1))];
    append(&mut model.traces, 0, "r", proto::Data::Record(fields));
    let tree = move || {
        let mut harness = tree_harness_of(model, ViewType::Plot);
        harness.get_by_label_contains("deep").click();
        harness.run();
        assert!(harness.state().1.contains(&path));
    };
    // the stack of a web page
    let page = std::thread::Builder::new().stack_size(1 << 20);
    page.spawn(tree).unwrap().join().unwrap();
}

#[test]
fn actions_views_check_the_actions_in_the_tree() {
    // verifies REQ_CTRL_VIEW
    let mut harness = tree_harness(ViewType::Actions);
    assert!(
        harness
            .get_by_label_contains("rpm")
            .accesskit_node()
            .is_disabled()
    );
    // the action is marked by its icon after its name
    assert!(harness.query_by_label(ACTION_ICON).is_some());
    harness.get_by_label_contains("speed").click();
    harness.run();
    assert_eq!(
        harness.state().1,
        BTreeSet::from(["motor/speed".to_owned()])
    );
    // a branch checks the actions below it
    harness.get_by_label_contains("speed").click();
    harness.run();
    harness.get_by_label_contains("motor").click();
    harness.run();
    assert_eq!(
        harness.state().1,
        BTreeSet::from(["motor/speed".to_owned()])
    );

    // the search applies to actions too
    harness.state_mut().0 = "rpm".to_owned();
    harness.run();
    assert!(harness.query_by_label_contains("speed").is_none());
}

#[test]
fn shown_actions_no_outpost_announces_can_be_unchecked() {
    // verifies REQ_SEL_STALE
    let mut harness = tree_harness(ViewType::Actions);
    harness.state_mut().1 = BTreeSet::from(["gone/reset".to_owned()]);
    harness.run();
    harness.get_by_label_contains("reset").click();
    harness.run();
    assert!(harness.state().1.is_empty());
    // once unchecked, it is gone from the tree
    harness.run();
    assert!(harness.query_by_label_contains("reset").is_none());
}

#[test]
fn actions_are_disabled_for_other_views() {
    // verifies REQ_CTRL_VIEW
    let mut harness = tree_harness(ViewType::Plot);
    assert!(
        harness
            .get_by_label_contains("speed")
            .accesskit_node()
            .is_disabled()
    );
    harness.get_by_label_contains("motor").click();
    harness.run();
    assert_eq!(harness.state().1, BTreeSet::from(["motor/rpm".to_owned()]));
}

/// Adds a record with the fields "temp" and "volt" at `path` to `model`.
fn add_record(model: &mut MemoryStore, path: &str) {
    append(
        &mut model.traces,
        0,
        path,
        proto::Data::Record(vec![
            ("temp".to_owned(), proto::Data::Float(1.0)),
            ("volt".to_owned(), proto::Data::Uint(3)),
        ]),
    );
}

fn add_trace(model: &mut MemoryStore, path: &str) {
    append(&mut model.traces, 0, path, proto::Data::Uint(1));
}

type PickState = (
    MemoryStore,
    BTreeSet<String>,
    BTreeSet<String>,
    String,
    Scope,
);

/// A harness showing the search field and the tree of `model` for a view picking
/// `picks`, with the picked paths and the wildcards, which are expanded in each
/// frame, the search and its scope.
fn pick_harness(model: MemoryStore, picks: Picks) -> Harness<'static, PickState> {
    let mut harness = harness_builder(egui::vec2(300.0, 400.0)).build_ui_state(
        move |ui, (model, paths, wildcards, search, scope): &mut PickState| {
            folders_menu(ui);
            search_ui(ui, search, scope, Some("Motor speed"));
            let selection = ViewSelection {
                paths,
                wildcards,
                picks,
            };
            expand_wildcards(model, selection);
            let selection = ViewSelection {
                paths,
                wildcards,
                picks,
            };
            show(
                ui,
                model,
                filter(search, *scope),
                Some(selection),
                &[],
                true,
            );
        },
        (
            model,
            BTreeSet::new(),
            BTreeSet::new(),
            String::new(),
            Scope::All,
        ),
    );
    harness.run();
    harness
}

fn set(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

#[test]
fn checking_a_branch_also_picks_what_is_added_to_it_later() {
    // verifies REQ_SEL_MARKS
    let mut model = MemoryStore::default();
    for path in ["motor/a", "motor/b", "cpu"] {
        add_trace(&mut model, path);
    }
    let mut harness = pick_harness(model, ViewType::Plot.into());
    click(&mut harness, "motor");
    assert_eq!(harness.state().1, set(&["motor/a", "motor/b"]));
    assert_eq!(harness.state().2, set(&["/motor"]));
    add_trace(&mut harness.state_mut().0, "motor/c");
    add_trace(&mut harness.state_mut().0, "other/d");
    harness.run();
    assert_eq!(harness.state().1, set(&["motor/a", "motor/b", "motor/c"]));

    // unchecking a trace below the wildcard ends the wildcard
    click(&mut harness, "a");
    assert_eq!(harness.state().1, set(&["motor/b", "motor/c"]));
    assert!(harness.state().2.is_empty());

    // checking the branch again picks all, unchecking it none
    click(&mut harness, "motor");
    assert_eq!(harness.state().2, set(&["/motor"]));
    click(&mut harness, "motor");
    assert!(harness.state().1.is_empty());
    assert!(harness.state().2.is_empty());

    // while searching, a branch picks only what matches, without a wildcard
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .focus();
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .type_text("b");
    harness.run();
    click(&mut harness, "motor");
    assert_eq!(harness.state().1, set(&["motor/b"]));
    assert!(harness.state().2.is_empty());

    // the same under Checked, where the branch does not show the others
    harness.state_mut().1 = set(&["motor/a", "motor/b"]);
    harness.state_mut().3.clear();
    harness.state_mut().4 = Scope::Checked;
    harness.run();
    click(&mut harness, "a");
    assert_eq!(harness.state().1, set(&["motor/b"]));
    click(&mut harness, "motor");
    add_trace(&mut harness.state_mut().0, "motor/d");
    harness.run();
    assert_eq!(harness.state().1, set(&["motor/a", "motor/b"]));
}

/// Adds a log record at `path` to `model`.
fn add_log(model: &mut MemoryStore, path: &str) {
    receive(model, "", &record(1, path, 2, "hi"));
}

#[test]
fn new_log_views_check_the_logs_of_all_paths_also_later_ones() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PICK
    let mut model = MemoryStore::default();
    add_trace(&mut model, "motor/rpm");
    add_log(&mut model, "motor");
    let mut harness = pick_harness(model, ViewType::Logs.into());
    let view = crate::widgets::view::View::new(ViewType::Logs, String::new());
    harness.state_mut().2 = view.wildcards;
    harness.run();
    assert_eq!(harness.state().1, set(&["motor"]));
    add_log(&mut harness.state_mut().0, "robot/arm");
    // without a path, of the target as a whole
    add_log(&mut harness.state_mut().0, "");
    harness.run();
    assert_eq!(
        harness.state().1,
        set(&["log/default", "motor", "robot/arm"])
    );

    // unchecking the logs of a path ends the wildcard
    harness.get_by_label("arm").click();
    harness.run();
    assert_eq!(harness.state().1, set(&["log/default", "motor"]));
    assert!(harness.state().2.is_empty());
}

#[test]
fn checking_the_log_folder_picks_the_log_paths_below_it_also_later_ones() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PICK
    let mut model = MemoryStore::default();
    for path in ["", "log/imu", "motor"] {
        add_log(&mut model, path);
    }
    let mut harness = pick_harness(model, ViewType::Logs.into());
    harness.get_by_label("log").click();
    harness.run();
    assert_eq!(harness.state().1, set(&["log/default", "log/imu"]));
    assert_eq!(harness.state().2, set(&["/log"]));
    add_log(&mut harness.state_mut().0, "log/motor/left");
    add_log(&mut harness.state_mut().0, "other");
    harness.run();
    assert_eq!(
        harness.state().1,
        set(&["log/default", "log/imu", "log/motor/left"])
    );
}

#[test]
fn shown_logs_of_paths_without_records_can_be_unchecked() {
    // verifies REQ_SEL_STALE
    let mut model = MemoryStore::default();
    add_log(&mut model, "motor");
    let mut harness = pick_harness(model, ViewType::Logs.into());
    harness.state_mut().1 = set(&["motor", "robot/arm"]);
    harness.run();
    harness.get_by_label("arm").click();
    harness.run();
    assert_eq!(harness.state().1, set(&["motor"]));
}

/// Adds an array of `len` floats at `path` to `model`.
fn add_array(model: &mut MemoryStore, path: &str, len: usize) {
    append(
        &mut model.traces,
        0,
        path,
        proto::Data::Array(vec![proto::Data::Float(1.0); len]),
    );
}

#[test]
fn xy_views_check_arrays_as_a_whole_apart_from_other_traces() {
    // verifies REQ_VIS_XY_ARRAYS
    let mut model = MemoryStore::default();
    add_trace(&mut model, "sensors/rpm");
    add_array(&mut model, "sensors/adc", MAX_LISTED_ELEMENTS + 1);
    add_array(&mut model, "sensors/wave", MAX_LISTED_ELEMENTS + 1);
    add_array(&mut model, "sensors/pos", 2);
    add_array(&mut model, "sensors/grid", 4);
    let mut tree = TraceTree::build(model.all_traces());
    // a branch picks the elements of small arrays, never whole arrays
    assert_eq!(
        tree.children["sensors"].paths(ViewType::Xy.into()),
        [
            "sensors/grid[0]",
            "sensors/grid[1]",
            "sensors/grid[2]",
            "sensors/grid[3]",
            "sensors/pos[0]",
            "sensors/pos[1]",
            "sensors/rpm"
        ]
    );
    // a big array can only be shown as a whole
    tree.retain_selectable(ViewType::Xy.into());
    assert!(tree.children["sensors"].children.contains_key("adc"));

    let mut harness = pick_harness(model, ViewType::Xy.into());
    click(&mut harness, "rpm");
    assert_eq!(harness.state().1, set(&["sensors/rpm"]));
    click(&mut harness, "adc");
    assert_eq!(harness.state().1, set(&["sensors/adc"]));
    click(&mut harness, "wave");
    assert_eq!(harness.state().1, set(&["sensors/adc", "sensors/wave"]));

    // checking other traces unchecks the arrays, and the other way round; a small
    // array checks its elements, as in other views
    click(&mut harness, "pos");
    assert_eq!(
        harness.state().1,
        set(&["sensors/pos[0]", "sensors/pos[1]"])
    );
    click(&mut harness, "adc");
    click(&mut harness, "sensors");
    assert!(harness.state().1.contains("sensors/pos[1]"));
    assert!(!harness.state().1.contains("sensors/adc"));
    assert_eq!(harness.state().2, set(&["/sensors"]));
    click(&mut harness, "adc");
    assert_eq!(harness.state().1, set(&["sensors/adc"]));
    assert!(harness.state().2.is_empty());
}

#[test]
fn tables_of_records_pick_records_and_folders_of_records() {
    // verifies REQ_VIS_TABLE
    let mut model = MemoryStore::default();
    add_record(&mut model, "devices/x");
    add_record(&mut model, "devices/y");
    add_trace(&mut model, "cpu");
    let picks = Picks {
        view_type: ViewType::Table,
        records: true,
    };
    let mut tree = TraceTree::build(model.all_traces());
    tree.fold_records();
    let devices = &tree.children["devices"];
    assert!(devices.children["x"].children.is_empty());
    assert_eq!(devices.paths(picks), ["devices/x", "devices/y"]);
    assert!(tree.children["cpu"].paths(picks).is_empty());
    tree.retain_selectable(picks);
    assert_eq!(keys(&tree), ["devices"]);

    // a wildcard picks the records added later, not their fields
    let (mut paths, mut wildcards) = (set(&["devices/x"]), set(&["/devices"]));
    add_record(&mut model, "devices/z");
    add_record(&mut model, "elsewhere/w");
    let selection = ViewSelection {
        paths: &mut paths,
        wildcards: &mut wildcards,
        picks,
    };
    expand_wildcards(&model, selection);
    assert_eq!(paths, set(&["devices/x", "devices/y", "devices/z"]));
}

#[test]
fn records_are_checked_as_a_whole_in_tables_of_records() {
    // verifies REQ_VIS_TABLE
    let mut model = MemoryStore::default();
    add_record(&mut model, "devices/x");
    add_trace(&mut model, "cpu");
    let picks = Picks {
        view_type: ViewType::Table,
        records: true,
    };
    let mut harness = pick_harness(model, picks);
    assert!(harness.query_by_label_contains("temp").is_none());
    assert!(
        harness
            .get_by_label_contains("cpu")
            .accesskit_node()
            .is_disabled()
    );
    harness.get_by_label_contains("x").click();
    harness.run();
    assert_eq!(harness.state().1, set(&["devices/x"]));
}

#[test]
fn element_indices_are_row_major() {
    // verifies REQ_VIS_LOG_PICK
    assert_eq!(element_indices(&[2, 3], 0), [0, 0]);
    assert_eq!(element_indices(&[2, 3], 4), [1, 1]);
    assert_eq!(element_indices(&[4], 3), [3]);
}

#[test]
fn the_tree_row_of_a_described_trace_has_its_description_on_hover() {
    // verifies REQ_META_HOVER
    let mut harness = tree_harness(ViewType::Plot);
    let at = harness.get_by_label(HASH).rect().center();
    hover_tooltip(&mut harness, at);
    assert!(harness.query_by_label_contains("motor/rpm").is_some());
    assert!(
        harness
            .query_by_label_contains("Speed of the shaft")
            .is_some()
    );
}

/// The traces "motor/rpm" and "motor/temp", the string "motor/mode" and the action
/// "motor/speed".
fn scope_model() -> MemoryStore {
    let mut model = MemoryStore::default();
    add_trace(&mut model, "motor/rpm");
    add_trace(&mut model, "motor/temp");
    let mode = proto::Data::String("idle".to_owned());
    append(&mut model.traces, 0, "motor/mode", mode);
    add_action(&mut model);
    model
}

/// The search, its scope, what the view named "Motor speed" picks if one is selected,
/// and what is checked for it.
type ScopeState = (String, Scope, Option<Picks>, BTreeSet<String>);

/// A harness `width` wide showing the search field and the tree of `model` for a plot
/// with "motor/rpm" checked.
fn scope_harness(model: MemoryStore, width: f32) -> Harness<'static, ScopeState> {
    let mut harness = harness_builder(egui::vec2(width, 400.0)).build_ui_state(
        move |ui, (search, scope, picks, paths): &mut ScopeState| {
            search_ui(ui, search, scope, picks.map(|_| "Motor speed"));
            let selection = picks.map(|picks| selection(paths, picks));
            show(ui, &model, filter(search, *scope), selection, &[], true);
        },
        (
            String::new(),
            Scope::All,
            Some(ViewType::Plot.into()),
            set(&["motor/rpm"]),
        ),
    );
    harness.run();
    harness
}

/// The label of the scope button showing `word`.
fn scope_label(word: &str) -> String {
    format!("{word} {CARET_DOWN}")
}

/// Which of `labels` the tree shows a row of.
fn shown<'a, S>(harness: &Harness<'_, S>, labels: &[&'a str]) -> Vec<&'a str> {
    (labels.iter().copied())
        .filter(|label| harness.query_by_label_contains(label).is_some())
        .collect()
}

#[test]
fn the_scope_narrows_the_tree_and_the_x_clears_it() {
    // verifies REQ_SEL_EMPTY, REQ_SEL_FILTER
    let mut harness = scope_harness(scope_model(), 300.0);
    let all = ["rpm", "temp", "mode", "speed"];
    assert_eq!(shown(&harness, &all), all);
    let field = harness.get_by_role(Role::TextInput).rect();
    let label = scope_label("All");
    let scope = harness.get_by_label(&label);
    assert_eq!(scope.accesskit_node().toggled(), Some(Toggled::False));
    assert!(field.contains_rect(scope.rect()));
    assert!(harness.query_by_label(X).is_none());
    // the menu names the view; plots show numbers and no actions
    for (choice, word, rows) in [
        (
            "What Motor speed can show",
            "Showable",
            &["rpm", "temp"][..],
        ),
        ("Checked for Motor speed", "Checked", &["rpm"]),
    ] {
        harness.get_by_label_contains(CARET_DOWN).click();
        harness.run();
        harness.get_by_label(choice).click();
        harness.run();
        assert_eq!(shown(&harness, &all), rows, "{word}");
        let label = scope_label(word);
        let scope = harness.get_by_label(&label);
        assert_eq!(scope.accesskit_node().toggled(), Some(Toggled::True));
        assert!(field.contains_rect(harness.get_by_label(X).rect()));
    }
    // the search looks in the scope
    harness.state_mut().0 = "temp".to_owned();
    harness.run();
    assert!(
        harness
            .query_by_label("Nothing matches the search")
            .is_some()
    );
    harness.get_by_label(X).click();
    harness.run();
    assert_eq!(harness.state().0, "");
    assert_eq!(harness.state().1, Scope::All);
    assert_eq!(shown(&harness, &all), all);
    assert!(harness.query_by_label(X).is_none());
    // text alone is something to clear
    harness.state_mut().0 = "rpm".to_owned();
    harness.run();
    assert!(harness.query_by_label(X).is_some());
}

#[test]
fn the_field_counts_the_checked_ones_the_search_hides() {
    // verifies REQ_SEL_HIDDEN
    let two = "2 checked traces don't match the search: motor/rpm, motor/temp";
    for (width, view_type, checked, search, count, hover) in [
        (
            300.0,
            ViewType::Plot,
            &["motor/rpm", "motor/temp"][..],
            "rpm",
            "+1 checked",
            "1 checked trace doesn't match the search: motor/temp",
        ),
        (
            300.0,
            ViewType::Plot,
            &["motor/rpm", "motor/temp"],
            "mode",
            "+2 checked",
            two,
        ),
        (
            200.0,
            ViewType::Plot,
            &["motor/rpm", "motor/temp"],
            "mode",
            "+2",
            two,
        ),
        (
            300.0,
            ViewType::Actions,
            &["motor/speed"],
            "rpm",
            "+1 checked",
            "1 checked action doesn't match the search: motor/speed",
        ),
        // also those not announced and without records
        (
            300.0,
            ViewType::Actions,
            &["gone/reset", "motor/speed"],
            "rpm",
            "+2 checked",
            "2 checked actions don't match the search: gone/reset, motor/speed",
        ),
        (
            300.0,
            ViewType::Logs,
            &["robot/arm"],
            "rpm",
            "+1 checked",
            "1 checked log doesn't match the search: robot/arm",
        ),
    ] {
        let mut harness = scope_harness(scope_model(), width);
        *harness.state_mut() = (
            search.to_owned(),
            Scope::All,
            Some(view_type.into()),
            set(checked),
        );
        harness.run();
        let field = harness.get_by_role(Role::TextInput).rect();
        let label = harness.get_by_label(count);
        assert!(field.contains_rect(label.rect()), "{count}");
        let at = label.rect().center();
        hover_tooltip(&mut harness, at);
        // egui nests the tooltip of a label under it, and names the label by it
        assert!(crate::widgets::view::tooltip::shown_rect(&harness.ctx).is_some());
        let label = harness.get_by_label(count);
        assert_eq!(label.accesskit_node().description(), Some(hover.into()));
        // the count goes with the search
        harness.state_mut().0.clear();
        harness.run();
        assert!(harness.query_by_label(count).is_none());
    }
    // an element of an array counts as its trace
    assert!(has_trace_or_element(&set(&["arr[1]"]), "arr"));
    assert!(!has_trace_or_element(&set(&["arr2"]), "arr"));
}

/// The search, its scope, what is checked for two plots and which of them is selected.
type StayState = (String, Scope, [BTreeSet<String>; 2], usize);

/// A change that ends the rows kept under Checked.
type Change = fn(&mut StayState);

#[test]
fn a_row_unchecked_under_checked_stays_until_the_pointer_leaves() {
    // verifies REQ_SEL_STAY
    let ends: [(&str, Change); 4] = [
        ("the pointer leaves", |_| {}),
        ("the search changes", |state| state.0 = "motor".to_owned()),
        ("the scope changes", |state| state.1 = Scope::All),
        ("the view changes", |state| state.3 = 1),
    ];
    // the type of the view, what stays checked and what is unchecked, also of an action
    // not announced and a log without records
    let views = [
        (ViewType::Plot, "motor/temp", "motor/rpm"),
        (ViewType::Actions, "motor/speed", "gone/reset"),
        (ViewType::Logs, "motor", "robot/arm"),
    ];
    let cases = (views.into_iter()).flat_map(|view| ends.map(|end| (view, end)));
    for ((view_type, checked, path), (end, change)) in cases {
        let name = path.rsplit('/').next().unwrap();
        let model = scope_model();
        let mut harness = harness_builder(egui::vec2(300.0, 400.0)).build_ui_state(
            move |ui, (search, scope, views, view): &mut StayState| {
                search_ui(ui, search, scope, Some("Motor speed"));
                let selection = selection(&mut views[*view], view_type);
                show(
                    ui,
                    &model,
                    filter(search, *scope),
                    Some(selection),
                    &[],
                    true,
                );
            },
            (
                String::new(),
                Scope::Checked,
                [set(&[path, checked]), set(&[checked])],
                0,
            ),
        );
        harness.run();
        harness.get_by_label_contains(name).click();
        harness.run();
        assert_eq!(harness.state().2[0], set(&[checked]));
        let row = harness.query_by_label_contains(name);
        assert_eq!(
            row.and_then(|row| row.accesskit_node().toggled()),
            Some(Toggled::False),
            "{path}: {end}"
        );
        change(harness.state_mut());
        if end == "the pointer leaves" {
            let field = harness.get_by_role(Role::TextInput).rect();
            harness.hover_at(field.center());
        }
        harness.run();
        harness.state_mut().1 = Scope::Checked;
        harness.run();
        assert!(
            harness.query_by_label_contains(name).is_none(),
            "{path}: {end}"
        );
    }
}

#[test]
fn the_empty_tree_says_why_in_five_sentences() {
    // verifies REQ_SEL_EMPTY
    let mut declared = MemoryStore::default();
    declare(&mut declared, "motor/volt", "V");
    let sentences = [
        "No traces, actions or logs received",
        "Nothing is checked for the selected view",
        "Nothing checked has arrived yet",
        "Nothing matches the search",
        "The selected view can show none of these",
    ];
    let plot = Picks::from(ViewType::Plot);
    let heatmap = Picks::from(ViewType::Heatmap);
    let records = Picks {
        view_type: ViewType::Table,
        records: true,
    };
    for (model, scope, picks, checked, search, sentence) in [
        (
            MemoryStore::default(),
            Scope::All,
            plot,
            &[][..],
            "",
            Some(0),
        ),
        // a declared trace is held, and a row
        (declared, Scope::All, plot, &[], "", None),
        (scope_model(), Scope::Checked, plot, &[], "", Some(1)),
        // checked, but not in the store: a trace has a row to uncheck it by, a record not
        (
            scope_model(),
            Scope::Checked,
            records,
            &["gone/imu"],
            "",
            Some(2),
        ),
        (scope_model(), Scope::All, plot, &[], "pressure", Some(3)),
        // not "Nothing checked matches the search"
        (
            scope_model(),
            Scope::Checked,
            plot,
            &["motor/rpm"],
            "temp",
            Some(3),
        ),
        (scope_model(), Scope::Showable, heatmap, &[], "rpm", Some(3)),
        // heatmaps show arrays only
        (scope_model(), Scope::Showable, heatmap, &[], "", Some(4)),
    ] {
        let mut harness = scope_harness(model, 300.0);
        *harness.state_mut() = (search.to_owned(), scope, Some(picks), set(checked));
        harness.run();
        let said: Vec<_> = (sentences.iter())
            .filter(|sentence| harness.query_by_label(sentence).is_some())
            .collect();
        assert_eq!(
            said,
            Vec::from_iter(sentence.map(|index| &sentences[index]))
        );
    }
}

#[test]
fn without_a_view_the_folders_still_open_and_close() {
    // verifies REQ_SEL_NO_VIEW
    let mut harness = scope_harness(scope_model(), 300.0);
    // the scope is kept for the next view, but not used
    harness.state_mut().1 = Scope::Checked;
    harness.state_mut().2 = None;
    harness.run();
    assert_eq!(harness.query_all_by_role(Role::CheckBox).count(), 0);
    assert!(harness.query_by_label_contains("temp").is_some());
    let label = scope_label("All");
    let scope = harness.get_by_label(&label);
    assert!(scope.accesskit_node().is_disabled());
    let caret = harness.get_by_label("Collapse");
    assert!(!caret.accesskit_node().is_disabled());
    caret.click();
    harness.run();
    assert!(harness.query_by_label_contains("rpm").is_none());
}

/// Hands the metadata of `path` with `unit` to `model`; without a unit it removes it.
fn declare(model: &mut MemoryStore, path: &str, unit: &str) {
    use crate::store::{Ingest, Input};
    let metadata = proto::TraceMetadata {
        path: path.to_owned(),
        unit: unit.to_owned(),
        description: match unit {
            "" => String::new(),
            unit => format!("{unit} of {path}"),
        },
        ..Default::default()
    };
    model.ingest("a", Input::Metadata(&metadata));
}

/// Hands a sample of `value` at `path` to `model` as recording.
fn receive_sample(model: &mut MemoryStore, path: &str, value: proto::Data) {
    receive(model, "a", &sample(1, path, value));
}

/// How many rows of the tree in `harness` show `icon` in their type column.
fn icons<S>(harness: &Harness<'_, S>, icon: &str) -> usize {
    harness.query_all_by_label(icon).count()
}

#[test]
fn declared_traces_are_rows_from_their_metadata_on() {
    // verifies REQ_SEL_DECLARED
    let mut model = MemoryStore::default();
    for path in ["motor/volt", "motor/temp"] {
        declare(&mut model, path, "V");
    }
    let mut harness = pick_harness(model, ViewType::Plot.into());
    assert_eq!(
        shown(&harness, &["motor", "volt", "temp", "amp"]),
        ["motor", "volt", "temp"]
    );
    // a sample keeps the row, a path without metadata gets one with its first sample
    let model = &mut harness.state_mut().0;
    receive_sample(model, "motor/volt", proto::Data::Float(1.0));
    receive_sample(model, "motor/amp", proto::Data::Float(1.0));
    harness.run();
    assert_eq!(
        shown(&harness, &["volt", "temp", "amp"]),
        ["volt", "temp", "amp"]
    );
    // metadata with only a path removes a declared trace
    declare(&mut harness.state_mut().0, "motor/temp", "");
    harness.run();
    assert_eq!(shown(&harness, &["volt", "temp", "amp"]), ["volt", "amp"]);
    // after Clear the traces with metadata are declared again
    harness.state_mut().0.clear();
    harness.run();
    assert_eq!(shown(&harness, &["volt", "amp"]), ["volt"]);
    assert_eq!(icons(&harness, DECLARED_ICON), 1);

    // the metadata of a recording without samples
    let metadata = proto::Message::TraceMetadata(proto::TraceMetadata {
        path: "pump/flow".to_owned(),
        unit: "l/min".to_owned(),
        ..Default::default()
    });
    let mut recorder = crate::store::recording::Recorder::default();
    recorder.push("", &frame(&metadata));
    let mut session = crate::store::session::Session::recording_from_start();
    let file = recorder.to_file();
    crate::store::recording::read_file(&file, |source, frame| {
        session.inbox(source, 0.0).frame(frame);
    })
    .unwrap();
    let harness = pick_harness(session.store, ViewType::Plot.into());
    assert_eq!(shown(&harness, &["pump", "flow"]), ["pump", "flow"]);
    assert_eq!(icons(&harness, DECLARED_ICON), 1);
}

#[test]
fn the_row_of_a_declared_trace_has_a_dashed_circle_until_its_first_sample() {
    // verifies REQ_SEL_DECLARED_ROW
    let mut model = MemoryStore::default();
    for path in ["motor/volt", "motor/acc", "motor/rpm"] {
        declare(&mut model, path, "V");
    }
    // not recording, only the latest value is kept
    let latest = sample(1, "motor/rpm", 1.0);
    crate::store::testing::receive_unrecorded(&mut model, "a", &latest);
    let mut harness = pick_harness(model, ViewType::Plot.into());
    assert_eq!(icons(&harness, DECLARED_ICON), 3);
    assert_eq!(icons(&harness, HASH), 0);
    let volt = harness.get_by_label("volt");
    assert!(!volt.accesskit_node().is_disabled());
    volt.click();
    harness.run();
    assert_eq!(harness.state().1, set(&["motor/volt"]));
    // the hover says what blip knows in place of the type
    let rows = harness
        .query_all_by_label(DECLARED_ICON)
        .collect::<Vec<_>>();
    let at = rows[2].rect().center();
    hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label("motor/volt\nNo samples yet\nV of motor/volt")
            .is_some()
    );

    let model = &mut harness.state_mut().0;
    receive_sample(model, "motor/volt", proto::Data::Float(1.0));
    let acc = proto::Data::Array(vec![proto::Data::Float(1.0), proto::Data::Float(2.0)]);
    receive_sample(model, "motor/acc", acc);
    harness.run();
    assert_eq!(icons(&harness, DECLARED_ICON), 1);
    assert_eq!(icons(&harness, HASH), 1);
    assert_eq!(icons(&harness, BRACKETS_SQUARE), 1);
    // the array lists its elements
    assert!(harness.query_by_label("Expand").is_some());
    let at = harness.get_by_label(HASH).rect().center();
    hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label("motor/volt\nfloat\nV of motor/volt")
            .is_some()
    );
    let model = &harness.state().0;
    let rpm = model.trace("motor/rpm").unwrap();
    assert_eq!(
        super::super::trace_hover(model, rpm),
        "motor/rpm\nNo samples yet\nV of motor/rpm"
    );
}

#[test]
fn declared_traces_can_be_checked_into_the_views_of_numbers() {
    // verifies REQ_SEL_DECLARED_PICK
    for view_type in [
        ViewType::Plot,
        ViewType::States,
        ViewType::Table,
        ViewType::Xy,
        ViewType::Distribution,
    ] {
        let mut model = MemoryStore::default();
        declare(&mut model, "motor/volt", "V");
        let mut harness = pick_harness(model, view_type.into());
        click(&mut harness, "volt");
        receive_sample(
            &mut harness.state_mut().0,
            "motor/volt",
            proto::Data::Uint(1),
        );
        harness.run();
        assert_eq!(
            harness.state().1,
            set(&["motor/volt"]),
            "{}",
            view_type.name()
        );
        assert_eq!(icons(&harness, HASH), 1, "{}", view_type.name());
    }

    // a folder picks its declared traces, also those declared later
    let mut model = MemoryStore::default();
    declare(&mut model, "motor/volt", "V");
    let mut harness = pick_harness(model, ViewType::Plot.into());
    click(&mut harness, "motor");
    declare(&mut harness.state_mut().0, "motor/temp", "°C");
    harness.run();
    assert_eq!(harness.state().1, set(&["motor/temp", "motor/volt"]));
    // checked in a plot, a trace that turns out to be an array stays checked whole
    let acc = proto::Data::Array(vec![proto::Data::Float(1.0), proto::Data::Float(2.0)]);
    receive_sample(&mut harness.state_mut().0, "motor/volt", acc);
    harness.run();
    assert!(harness.state().1.contains("motor/volt"));

    // a heatmap can check it only once its samples are arrays
    let mut model = MemoryStore::default();
    declare(&mut model, "motor/map", "V");
    let mut harness = pick_harness(model, ViewType::Heatmap.into());
    assert!(harness.get_by_label("map").accesskit_node().is_disabled());
    let map = proto::Data::Array(vec![proto::Data::Float(1.0), proto::Data::Float(2.0)]);
    receive_sample(&mut harness.state_mut().0, "motor/map", map);
    harness.run();
    assert!(!harness.get_by_label("map").accesskit_node().is_disabled());
}

#[test]
fn a_checked_trace_neither_received_nor_declared_has_a_row_to_uncheck() {
    // verifies REQ_SEL_STALE
    let mut harness = scope_harness(scope_model(), 300.0);
    harness.state_mut().1 = Scope::Checked;
    harness.state_mut().3 = set(&["gone/x"]);
    harness.run();
    assert_eq!(shown(&harness, &["gone", "x"]), ["gone", "x"]);
    let at = harness.get_by_label(STALE_ICON).rect().center();
    hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label("gone/x\nNot received or declared")
            .is_some()
    );
    // unchecked under Checked, it stays until the pointer leaves the tree
    harness.get_by_label("x").click();
    harness.run();
    assert!(harness.state().3.is_empty());
    let x = harness.get_by_label("x");
    assert_eq!(x.accesskit_node().toggled(), Some(Toggled::False));
    let field = harness.get_by_role(Role::TextInput).rect();
    harness.hover_at(field.center());
    harness.run();
    harness.run();
    assert!(harness.query_by_label("x").is_none());

    // declared, then received, it is the row of either in its place
    let mut harness = pick_harness(MemoryStore::default(), ViewType::Plot.into());
    harness.state_mut().1 = set(&["gone/x"]);
    harness.run();
    assert_eq!(icons(&harness, STALE_ICON), 1);
    declare(&mut harness.state_mut().0, "gone/x", "V");
    harness.run();
    assert_eq!(
        (icons(&harness, STALE_ICON), icons(&harness, DECLARED_ICON)),
        (0, 1)
    );
    receive_sample(
        &mut harness.state_mut().0,
        "gone/x",
        proto::Data::Float(1.0),
    );
    harness.run();
    assert_eq!(
        (icons(&harness, DECLARED_ICON), icons(&harness, HASH)),
        (0, 1)
    );
    assert_eq!(shown(&harness, &["gone", "x"]), ["gone", "x"]);

    // a record declared by its own metadata and an element of a declared array are no
    // stale rows, neither before nor after their data arrives
    let record = proto::Data::Record(vec![("x".to_owned(), proto::Data::Float(1.0))]);
    let array = proto::Data::Array(vec![proto::Data::Float(1.0), proto::Data::Float(2.0)]);
    for (declared, checked, value) in [("imu", "imu", record), ("adc", "adc[0]", array)] {
        let mut model = MemoryStore::default();
        declare(&mut model, declared, "V");
        let mut harness = pick_harness(model, ViewType::Plot.into());
        harness.state_mut().1 = set(&[checked]);
        harness.run();
        assert_eq!(icons(&harness, STALE_ICON), 0, "{checked}");
        receive_sample(&mut harness.state_mut().0, declared, value);
        harness.run();
        assert_eq!(icons(&harness, STALE_ICON), 0, "{checked}");
    }
}
