use super::*;
use crate::widgets::testing::harness_builder;
use crate::widgets::view::ViewType;
use crate::workbench::layout::Layout;

fn preset(name: &str) -> Preset {
    Preset::new(name.to_owned())
}

/// Why reading `bytes` as the file `a.json` fails.
fn refused(bytes: &[u8]) -> String {
    read("a.json", bytes)
        .err()
        .expect("the presets are refused")
}

/// A storage in memory.
#[derive(Default)]
struct Memory(std::collections::HashMap<String, String>);

impl Memory {
    fn load(&self) -> Presets {
        Presets::load(|key| self.0.get(key).cloned())
    }
    fn save(&mut self, presets: &mut Presets) {
        for (key, value) in presets.save(|key| self.0.get(key).cloned()) {
            self.0.insert(key.to_owned(), value);
        }
    }
}

#[test]
fn presets_survive_a_file() {
    // verifies REQ_FILE_PRESETS
    let mut layout = Layout::default();
    layout.add_view(ViewType::Plot);
    let mut first = preset("Bench");
    first.layout = layout.to_saved();
    first.connections.push(Connection {
        name: "target".to_owned(),
        address: "ws://10.0.0.2:3000/ws/target".to_owned(),
    });
    let presets = [first, preset("Field")];
    let bytes = write(&presets);
    let read = read("presets.json", &bytes).unwrap();
    assert_eq!(write(&read), bytes);
    assert!(is_presets(&bytes));
    assert!(!is_presets(b"{\"presets\": []}"));
    assert!(!is_presets(b"not json"));
}

#[test]
fn the_demo_presets_are_read() {
    // verifies REQ_FILE_PRESETS_V3, REQ_LIB_COMPAT
    let bytes = include_bytes!("../../../../blip/tests/data/demo-presets.json");
    assert!(is_presets(bytes));
    let presets = read("demo-presets.json", bytes).unwrap();
    assert_eq!(presets[0].name, "Demo");
    assert!(presets[0].layout.is_some());
}

#[test]
fn presets_of_newer_versions_and_broken_names_are_refused() {
    // verifies REQ_FILE_PRESETS_CHECKED, REQ_FILE_PRESETS_V3
    let newer = format!(r#"{{"version": {}, "presets": []}}"#, VERSION + 1);
    assert_eq!(
        refused(newer.as_bytes()),
        "a.json holds presets of a newer version of blip"
    );
    let empty = br#"{"version": 1, "presets": []}"#;
    assert_eq!(refused(empty), "a.json holds no presets");
    let blank = br#"{"version": 1, "presets": [{"name": " "}]}"#;
    assert_eq!(refused(blank), "a.json holds a preset without a name");
    let twice = br#"{"version": 1, "presets": [{"name": "A"}, {"name": "A "}]}"#;
    assert_eq!(refused(twice), "a.json holds two presets named A");
}

#[test]
fn layout_files_of_earlier_versions_are_told_apart() {
    // verifies REQ_FILE_PRESETS_V3
    let layout = br#"{"version": 5, "root": {"name": "", "kind": "Tabs", "children": []}}"#;
    assert!(is_presets(layout));
    assert_eq!(
        refused(layout),
        "a.json is a layout file of an earlier version of blip, which presets replace"
    );
    // a newer file is told as such, whatever else it holds
    let newer = format!(r#"{{"version": {}, "sets": []}}"#, VERSION + 1);
    assert!(is_presets(newer.as_bytes()));
    assert!(refused(newer.as_bytes()).ends_with("of a newer version of blip"));
}

#[test]
fn the_connections_of_read_presets_are_kept_apart() {
    // verifies REQ_FILE_PRESETS_CHECKED
    let file = br#"{"version": 1, "presets": [{"name": "A", "connections": [
        {"name": "a", "address": "ws://a"},
        {"name": "b", "address": " ws://a "},
        {"name": "a", "address": "ws://b"},
        {"address": ""}
    ]}]}"#;
    let presets = read("a.json", file).unwrap();
    let connections: Vec<(&str, &str)> = (presets[0].connections.iter())
        .map(|c| (c.name.as_str(), c.address.as_str()))
        .collect();
    assert_eq!(connections, [("a", "ws://a"), ("", "ws://b")]);
}

#[test]
fn importing_while_a_dialog_is_open_is_refused() {
    // verifies REQ_LIB_COMPAT
    let mut presets = Presets::default();
    assert!(
        presets
            .start_import("a.json".to_owned(), vec![preset("A")])
            .is_ok()
    );
    let error = presets.start_import("b.json".to_owned(), vec![preset("B")]);
    assert_eq!(
        error.unwrap_err(),
        "b.json is not imported while a dialog of the presets is open"
    );
}

/// The presets, whether recording, and the names of the presets imported.
type ImportState = (Presets, bool, Option<Vec<String>>);

/// A harness showing the dialog to import the default preset and a new one.
fn importing(recording: bool) -> egui_kittest::Harness<'static, ImportState> {
    let mut presets = Presets::default();
    let file = vec![preset(DEFAULT_NAME), preset("New")];
    presets.start_import("a.json".to_owned(), file).unwrap();
    let mut harness = harness_builder(egui::vec2(600.0, 400.0)).build_ui_state(
        |ui, (presets, recording, imported): &mut ImportState| {
            if let Some(Action::Imported(taken)) = presets.dialog_ui(ui.ctx(), *recording) {
                *imported = Some(taken.into_iter().map(|p| p.name).collect());
            }
        },
        (presets, recording, None),
    );
    harness.run();
    harness
}

#[test]
fn the_active_preset_is_not_replaced_while_recording() {
    // verifies REQ_FILE_PRESETS, REQ_PRESETS_RULES
    use egui_kittest::kittest::Queryable;

    let mut harness = importing(true);
    harness.get_by_label("Import").click();
    harness.run();
    assert_eq!(harness.state().2, Some(vec!["New".to_owned()]));

    // stopping recording brings the choice back
    let mut harness = importing(true);
    harness.state_mut().1 = false;
    harness.run();
    // the active preset is replaced now, which the button tells
    harness.get_by_label("Import and replace").click();
    harness.run();
    let both = vec![DEFAULT_NAME.to_owned(), "New".to_owned()];
    assert_eq!(harness.state().2, Some(both));
}

#[test]
fn a_generated_preset_needs_only_a_name() {
    // verifies REQ_LIB_COMPAT
    let presets = read("a.json", br#"{"version": 1, "presets": [{"name": "A"}]}"#).unwrap();
    assert!(presets[0].connections.is_empty());
    assert!(presets[0].layout.is_none());
}

#[test]
fn presets_are_kept_with_the_active_one() {
    // verifies REQ_PERSIST_STATE
    let mut storage = Memory::default();
    assert_eq!(storage.load().names(), [DEFAULT_NAME]);

    let mut presets = Presets::default();
    add_empty(&mut presets);
    add_empty(&mut presets);
    presets.switch(1);
    storage.save(&mut presets);
    let loaded = storage.load();
    assert_eq!(loaded.names(), [DEFAULT_NAME, "Preset 1", "Preset 2"]);
    assert_eq!(loaded.active().name, "Preset 1");
}

#[test]
fn presets_kept_before_load_and_are_kept_alike() {
    // verifies REQ_PERSIST_STATE
    let kept = "{\n  \"version\": 3,\n  \"presets\": [\n    {\n      \"name\": \"A\",\n      \
                \"connections\": [],\n      \"layout\": null\n    },\n    {\n      \
                \"name\": \"B\",\n      \"connections\": [],\n      \"layout\": null\n    }\n  ]\n}";
    let storage = Memory(
        [("presets", kept), ("active preset", "B")]
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .into(),
    );
    let mut presets = storage.load();
    assert_eq!(presets.active().name, "B");
    let mut again = Memory::default();
    again.save(&mut presets);
    assert_eq!(again.0, storage.0);
}

#[test]
fn kept_presets_that_cannot_be_read_are_not_lost() {
    // verifies REQ_PERSIST_UNREAD
    // those of a newer blip are left as they are
    let mut storage = Memory::default();
    let newer = format!(r#"{{"version": {}, "presets": []}}"#, VERSION + 1);
    storage.0.insert(PRESETS_KEY.to_owned(), newer.clone());
    let mut presets = storage.load();
    assert_eq!(presets.names(), [DEFAULT_NAME]);
    assert!(presets.take_problem().unwrap().contains("newer version"));
    assert!(presets.take_problem().is_none());
    add_empty(&mut presets);
    storage.save(&mut presets);
    assert_eq!(storage.0.get(PRESETS_KEY), Some(&newer));

    // also when it kept them while this one runs
    let mut presets = Presets::default();
    storage.save(&mut presets);
    assert_eq!(storage.0.get(PRESETS_KEY), Some(&newer));

    // damaged ones are kept aside
    let mut storage = Memory::default();
    storage.0.insert(PRESETS_KEY.to_owned(), "{".to_owned());
    let mut presets = storage.load();
    assert!(
        presets
            .take_problem()
            .unwrap()
            .contains("unread presets aside")
    );
    storage.save(&mut presets);
    assert_eq!(storage.0.get(UNREAD_KEY).map(String::as_str), Some("{"));
    assert_eq!(storage.load().names(), [DEFAULT_NAME]);
}

#[test]
fn two_windows_keep_the_presets_of_each_other() {
    // verifies REQ_PERSIST_WINDOWS
    let mut storage = Memory::default();
    let mut presets = Presets::default();
    presets.import(["A", "B", "C", "D"].map(preset).into());
    presets.switch(1);
    storage.save(&mut presets);
    let shown = |presets: &Presets, name: &str| {
        let index = presets.index_of(name).unwrap();
        presets.list[index].connections.len()
    };
    let store = |presets: &mut Presets, count: usize| {
        let connection = |index| Connection {
            name: format!("c{index}"),
            address: format!("ws://c{index}"),
        };
        presets.store(None, (0..count).map(connection).collect());
    };

    // both show A; the first changes it, deletes D and adds one
    let (mut first, mut second) = (storage.load(), storage.load());
    store(&mut first, 2);
    first.switch(4);
    first.delete();
    first.add_new("New".to_owned(), None);
    storage.save(&mut first);
    // the second, left alone, keeps all of that but shows A as it did
    storage.save(&mut second);
    let kept = storage.load();
    assert_eq!(kept.names(), [DEFAULT_NAME, "A", "B", "C", "New"]);
    assert_eq!((shown(&kept, "A"), shown(&second, "A")), (2, 1));
    assert_eq!(second.active().name, "A");

    // it takes the A of the first once it shows another
    second.switch(second.index_of("B").unwrap());
    storage.save(&mut second);
    assert_eq!(shown(&second, "A"), 2);
    // each changes one: both are kept; of one that both change, the last stays
    store(&mut second, 3);
    storage.save(&mut second);
    store(&mut first, 4);
    storage.save(&mut first);
    let kept = storage.load();
    assert_eq!((shown(&kept, "B"), shown(&kept, "New")), (3, 4));
    first.switch(first.index_of("B").unwrap());
    store(&mut first, 5);
    storage.save(&mut first);
    storage.save(&mut second);
    assert_eq!(shown(&storage.load(), "B"), 5);

    // the preset one shows is deleted in the other: it stays in sight, but is not kept
    first.delete();
    storage.save(&mut first);
    storage.save(&mut second);
    assert_eq!(second.active().name, "B");
    assert!(storage.load().index_of("B").is_none());
    // unless it changes
    store(&mut second, 1);
    storage.save(&mut second);
    assert_eq!(shown(&storage.load(), "B"), 1);
}

#[test]
fn what_one_window_keeps_is_not_taken_for_a_change_of_another() {
    // verifies REQ_PERSIST_WINDOWS
    let mut storage = Memory::default();
    let mut presets = Presets::default();
    presets.add_new("A".to_owned(), None);
    // a save while a dialog is open, then the preset is deleted
    presets.dialog = Some(Dialog::Delete { shown: true });
    storage.save(&mut presets);
    presets.dialog = None;
    presets.delete();
    storage.save(&mut presets);
    assert_eq!(storage.load().names(), [DEFAULT_NAME]);

    // what is kept does not arrive, e.g. as the storage is full
    let mut full = storage.load();
    full.add_new("B".to_owned(), None);
    full.switch(0);
    for _ in 0..2 {
        full.save(|key| storage.0.get(key).cloned());
        assert_eq!(full.names(), [DEFAULT_NAME, "B"]);
    }
}

#[test]
fn what_a_view_picks_by_itself_is_no_change_over_the_one_of_another_window() {
    // verifies REQ_PERSIST_WINDOWS
    let logs = |path: &str| {
        let mut layout = Layout::default();
        layout.add_view(ViewType::Logs);
        let view = layout.selected_view_mut().unwrap();
        view.selection_mut().unwrap().paths.insert(path.to_owned());
        layout.to_saved()
    };
    let mut storage = Memory::default();
    let mut first = Presets::default();
    first.store(logs("a"), vec![]);
    storage.save(&mut first);
    let mut second = storage.load();
    // a log arrives in the second: kept, until the first changes the preset
    second.store(logs("b"), vec![]);
    storage.save(&mut second);
    assert_eq!(storage.load().active().json(), second.active().json());
    first.store(None, vec![]);
    storage.save(&mut first);
    storage.save(&mut second);
    assert!(storage.load().active().layout.is_none());
}

/// Adds an empty preset with the name the dialog offers.
fn add_empty(presets: &mut Presets) {
    let name = presets.new_name(None);
    presets.add_new(name, None);
}

#[test]
fn new_presets_are_empty_or_copies_with_unused_names_and_become_active() {
    // verifies REQ_CONN_LIST, REQ_PRESETS_DIALOGS
    let mut presets = Presets::default();
    presets.list[0].connections.clear();
    assert_eq!(presets.new_name(None), "Preset 1");
    add_empty(&mut presets);
    assert_eq!(presets.active().name, "Preset 1");
    assert!(!presets.active().connections.is_empty());

    assert_eq!(presets.new_name(Some(0)), "Default copy");
    presets.add_new("Bench".to_owned(), Some(0));
    assert_eq!(presets.names(), [DEFAULT_NAME, "Preset 1", "Bench"]);
    assert!(presets.active().connections.is_empty());
    presets.add_new(presets.new_name(Some(0)), Some(0));
    assert_eq!(presets.active().name, "Default copy");
    assert_eq!(presets.new_name(Some(0)), "Default copy 2");
}

#[test]
fn deleting_makes_a_neighbour_active_but_keeps_the_last_preset() {
    // verifies REQ_PRESETS_RULES
    let mut presets = Presets::default();
    add_empty(&mut presets);
    add_empty(&mut presets);
    presets.switch(1);
    presets.delete();
    assert_eq!(presets.names(), [DEFAULT_NAME, "Preset 2"]);
    assert_eq!(presets.active().name, "Preset 2");
    presets.delete();
    assert_eq!(presets.active().name, DEFAULT_NAME);
    presets.delete();
    assert_eq!(presets.names(), [DEFAULT_NAME]);
}

#[test]
fn importing_replaces_presets_of_the_same_name() {
    // verifies REQ_FILE_PRESETS
    let mut presets = Presets::default();
    add_empty(&mut presets);
    presets.switch(0);
    let mut replacement = preset("Preset 1");
    replacement.connections.clear();
    assert!(!presets.import(vec![replacement, preset("New")]));
    assert_eq!(presets.names(), [DEFAULT_NAME, "Preset 1", "New"]);
    assert!(presets.list[1].connections.is_empty());
    assert_eq!(presets.active().name, DEFAULT_NAME);

    assert!(presets.import(vec![preset(DEFAULT_NAME)]));
}

#[test]
fn exports_hold_the_chosen_presets() {
    // verifies REQ_FILE_PRESETS
    let mut presets = Presets::default();
    add_empty(&mut presets);
    add_empty(&mut presets);
    let exported = read("a.json", &presets.export(&[0, 2])).unwrap();
    let exported: Vec<&str> = exported.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(exported, [DEFAULT_NAME, "Preset 2"]);
}

#[test]
fn presets_are_written_as_version_3_and_versions_1_and_2_are_read() {
    // verifies REQ_FILE_PRESETS_V3, REQ_LIB_COMPAT, REQ_META_SAVED
    let bytes = write(&[preset("A")]);
    let mut json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["version"], 3);
    let current = read("a.json", &bytes).unwrap();
    for version in [1, 2] {
        json["version"] = version.into();
        let older = read("a.json", json.to_string().as_bytes()).unwrap();
        assert_eq!(write(&older), write(&current));
    }
    // a file of a newer blip is refused, naming the file
    assert_eq!(
        refused(br#"{"version": 4, "presets": []}"#),
        "a.json holds presets of a newer version of blip"
    );
    // the Fit to of a plot and a Labels format are written and read back
    let file = br#"{"version": 2, "presets": [{"name": "A", "layout": {"name": "",
        "kind": "Tabs", "children": [{"View": {"name": "P", "formats": {"m": "Labels"},
        "kind": {"Plot": {"traces": ["m"], "fit": "Values"}}}}]}}]}"#;
    let presets = read("a.json", file).unwrap();
    assert_eq!(read("a.json", &write(&presets)).unwrap().len(), 1);
    let json = String::from_utf8(write(&presets)).unwrap();
    assert!(json.contains(r#""fit": "Values""#), "{json}");
    assert!(json.contains(r#""m": "Labels""#), "{json}");
    assert_eq!(
        write(&read("a.json", json.as_bytes()).unwrap()),
        json.as_bytes()
    );
}

#[test]
fn a_layout_is_kept_in_a_preset_as_it_is() {
    // verifies REQ_LAY_BARE_SAVED, REQ_LAY_SPLIT, REQ_LIB_LAYOUT_SAVED
    let view = r#"{"View": {"name": "P", "kind": {"Plot": {"traces": ["m"]}}}}"#;
    let group = |kind: &str, extra: &str, children: [&str; 2]| {
        let [a, b] = children;
        format!(r#"{{"Group": {{"name": "G", "kind": "{kind}", {extra} "children": [{a}, {b}]}}}}"#)
    };
    let split = r#""shares": [1.0, 2.0],"#;
    let layouts = [
        None,
        Some(view.to_owned()),
        Some(group("Vertical", split, [view, view])),
        Some(group("Horizontal", split, [view, view])),
        Some(group("Tabs", r#""active": 1,"#, [view, view])),
    ];
    for json in layouts {
        let saved: Option<Node> = json
            .as_deref()
            .map(|json| serde_json::from_str(json).unwrap());
        let mut presets = Presets::default();
        presets.store(Layout::from_saved(saved.clone()).to_saved(), vec![]);
        let mut storage = Memory::default();
        storage.save(&mut presets);
        let kept = storage.load().active().layout.clone();
        let loaded = Layout::from_saved(kept).to_saved();
        assert_eq!(
            serde_json::to_value(&loaded).unwrap(),
            serde_json::to_value(&saved).unwrap(),
            "{json:?}"
        );
    }
}

#[test]
fn layouts_of_versions_1_and_2_load_as_a_group_of_tabs_or_as_nothing() {
    // verifies REQ_FILE_PRESETS_V3, REQ_LIB_COMPAT
    let file = |version: u32, layout: &str| {
        format!(r#"{{"version": {version}, "presets": [{{"name": "A", "layout": {layout}}}]}}"#)
    };
    let tab = |name: &str, children: &str| {
        format!(
            r#"{{"Group": {{"name": "{name}", "kind": "Vertical", "children": [{children}]}}}}"#
        )
    };
    let tabs = |children: &str| {
        format!(r#"{{"name": "", "kind": "Tabs", "active": 1, "children": [{children}]}}"#)
    };
    let view = r#"{"View": {"name": "P", "kind": {"Logs": {}}}}"#;
    let with_view = tabs(&format!("{}, {}", tab("One", ""), tab("Two", view)));
    let empty_tabs = tabs(&format!("{}, {}", tab("One", ""), tab("Two", "")));
    for version in [1, 2] {
        let layout = |json: &str| {
            let presets = read("a.json", file(version, json).as_bytes()).unwrap();
            serde_json::to_value(&presets[0].layout).unwrap()
        };
        let group: Group = serde_json::from_str(&with_view).unwrap();
        let unchanged = serde_json::to_value(Some(Node::Group(group))).unwrap();
        assert_eq!(layout(&with_view), unchanged);
        assert_eq!(layout(&empty_tabs), serde_json::Value::Null);
        assert_eq!(layout(&tabs("")), serde_json::Value::Null);
    }
}

/// The presets, whether recording, and what the dialog asked for.
type DialogState = (Presets, bool, Option<Action>);

/// A harness showing `dialog` of the presets Default and Other, not run yet.
fn showing(dialog: Dialog) -> egui_kittest::Harness<'static, DialogState> {
    let mut presets = Presets::default();
    add_empty(&mut presets);
    presets.switch(0);
    presets.dialog = Some(dialog);
    harness_builder(egui::vec2(600.0, 400.0)).build_ui_state(
        |ui, (presets, recording, action): &mut DialogState| {
            if let Some(asked) = presets.dialog_ui(ui.ctx(), *recording) {
                *action = Some(asked);
            }
        },
        (presets, false, None),
    )
}

#[test]
fn the_rename_field_takes_the_focus_once_with_the_name_selected() {
    // verifies REQ_PRESETS_DIALOGS
    use egui_kittest::kittest::Queryable;

    let name = DEFAULT_NAME.to_owned();
    let focused = false;
    let mut harness = showing(Dialog::Rename { name, focused });
    harness.run();
    assert!(
        harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .is_focused()
    );
    // typing replaces the selected name
    harness.event(egui::Event::Text("Bench".to_owned()));
    harness.run();
    let Some(Dialog::Rename { name, .. }) = &harness.state().0.dialog else {
        panic!("the dialog stays open");
    };
    assert_eq!(name, "Bench");
    // Tab moves on to the buttons
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(
        !harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .is_focused()
    );
}

#[test]
fn a_new_preset_starts_from_the_chosen_one_with_a_name_that_follows_it() {
    // verifies REQ_PRESETS_DIALOGS
    use egui_kittest::kittest::Queryable;

    let new = |name: &str, focused| Dialog::New {
        from: None,
        name: name.to_owned(),
        focused,
    };
    let mut harness = showing(new("Preset 2", false));
    harness.run();
    harness.get_by_label("Start from").click();
    harness.run();
    harness.get_by_label(DEFAULT_NAME).click();
    harness.run();
    let Some(Dialog::New { name, .. }) = &harness.state().0.dialog else {
        panic!("the dialog stays open");
    };
    assert_eq!(name, "Default copy");
    harness.get_by_label("Create").click();
    harness.run();
    let Some(Action::New { name, from }) = &harness.state().2 else {
        panic!("Create adds the preset");
    };
    assert_eq!((name.as_str(), *from), ("Default copy", Some(0)));

    // an edited name stays
    let mut harness = showing(new("Bench", true));
    harness.run();
    harness.get_by_label("Start from").click();
    harness.run();
    harness.get_by_label("Preset 1").click();
    harness.run();
    let Some(Dialog::New { name, from, .. }) = &harness.state().0.dialog else {
        panic!("the dialog stays open");
    };
    assert_eq!((name.as_str(), *from), ("Bench", Some(1)));
}

#[test]
fn deleting_a_preset_is_confirmed_with_enter_or_kept_with_escape() {
    // verifies REQ_PRESETS_DIALOGS
    use egui_kittest::kittest::Queryable;

    // the Enter that opened the dialog does not confirm it
    let mut harness = showing(Dialog::Delete { shown: false });
    harness.run();
    // as if the dialog opened in the frame that Enter is pressed in
    harness.state_mut().0.dialog = Some(Dialog::Delete { shown: false });
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(harness.state().2.is_none());
    assert!(harness.state().0.has_dialog());
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(matches!(harness.state().2, Some(Action::Delete)));
    assert!(!harness.state().0.has_dialog());

    let mut harness = showing(Dialog::Delete { shown: false });
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(harness.state().2.is_none());
    assert!(!harness.state().0.has_dialog());

    let mut harness = showing(Dialog::Delete { shown: false });
    harness.run();
    harness.get_by_label("Delete").click();
    harness.run();
    assert!(matches!(harness.state().2, Some(Action::Delete)));
}

/// A harness showing the presets menu of `presets`, run once.
fn menu(presets: Presets, recording: bool) -> egui_kittest::Harness<'static, Presets> {
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        move |ui, presets: &mut Presets| {
            presets.menu_ui(ui, recording);
        },
        presets,
    );
    harness.run();
    harness
}

#[test]
fn the_presets_menu_tells_while_changes_are_not_kept() {
    // verifies REQ_PRESETS_DIALOGS
    use egui_kittest::kittest::Queryable;

    let menu = |presets| {
        let harness = menu(presets, false);
        harness.query_by_label_contains(NOT_KEPT).is_some()
    };
    assert!(!menu(Presets::default()));
    let mut storage = Memory::default();
    let newer = format!(r#"{{"version": {}, "presets": []}}"#, VERSION + 1);
    storage.0.insert(PRESETS_KEY.to_owned(), newer);
    let mut presets = storage.load();
    // it stays after the problem was told
    presets.take_problem();
    assert!(menu(presets));
}

#[test]
fn new_and_delete_are_disabled_while_recording() {
    // verifies REQ_PRESETS_RULES
    use egui_kittest::kittest::{NodeT, Queryable};

    for recording in [false, true] {
        let mut presets = Presets::default();
        add_empty(&mut presets);
        let harness = menu(presets, recording);
        for item in ["New preset…", "Delete preset…"] {
            let node = harness.get_by_label(item);
            assert_eq!(node.accesskit_node().is_disabled(), recording, "{item}");
        }
    }
}

#[test]
fn a_blank_or_taken_name_is_refused_with_its_reason() {
    // verifies REQ_PRESETS_RULES
    use egui_kittest::kittest::{NodeT, Queryable};

    let new = |name: &str| Dialog::New {
        from: None,
        name: name.to_owned(),
        focused: true,
    };
    let rename = |name: &str| Dialog::Rename {
        name: name.to_owned(),
        focused: true,
    };
    let blank = Some("A preset needs a name");
    let taken = Some("Another preset has this name");
    // the presets are Default, active, and Preset 1
    for (dialog, apply, problem) in [
        (new(" "), "Create", blank),
        (new("Preset 1"), "Create", taken),
        (new(DEFAULT_NAME), "Create", taken),
        (new("Bench"), "Create", None),
        (rename(""), "Rename", blank),
        (rename("Preset 1"), "Rename", taken),
        (rename(DEFAULT_NAME), "Rename", None),
    ] {
        let mut harness = showing(dialog);
        harness.run();
        let disabled = harness.get_by_label(apply).accesskit_node().is_disabled();
        assert_eq!(disabled, problem.is_some(), "{apply} {problem:?}");
        for told in [blank, taken].into_iter().flatten() {
            let shown = harness.query_by_label(told).is_some();
            assert_eq!(shown, problem == Some(told), "{apply} {told}");
        }
    }
}

#[test]
fn the_demo_plots_fit_to_the_expected_range() {
    // verifies REQ_LIB_COMPAT, REQ_META_FIT_PLOT
    let bytes = include_bytes!("../../../../blip/tests/data/demo-presets.json");
    let json: serde_json::Value =
        serde_json::from_slice(&write(&read("demo-presets.json", bytes).unwrap())).unwrap();
    // the plots of the demo have no fit saved, so they get the default
    assert!(!json.to_string().contains(r#""fit":"Values""#));
}
