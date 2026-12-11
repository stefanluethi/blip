use super::*;

#[test]
fn the_message_rate_is_measured_per_second() {
    let mut rate = MessageRate::default();
    rate.update(10.0, 0);
    rate.update(10.5, 300);
    assert_eq!(rate.per_second, None);
    rate.update(11.0, 200);
    assert_eq!(rate.per_second, Some(500.0));
    rate.update(11.2, 50);
    assert_eq!(rate.per_second, Some(500.0));
}

#[test]
fn thousands_are_grouped() {
    assert_eq!(group_thousands(7), "7");
    assert_eq!(group_thousands(1284), "1\u{202f}284");
    assert_eq!(group_thousands(1_234_567), "1\u{202f}234\u{202f}567");
}

fn value(timestamp: u64) -> proto::Message {
    value_of("rpm", timestamp)
}

fn value_of(path: &str, timestamp: u64) -> proto::Message {
    proto::Message::Sample(proto::Sample {
        timestamp,
        path: path.to_owned(),
        value: proto::Data::Uint(1),
    })
}

fn unit() -> proto::Message {
    unit_of("rpm")
}

fn unit_of(path: &str) -> proto::Message {
    proto::Message::TraceMetadata(proto::TraceMetadata {
        path: path.to_owned(),
        unit: "rpm".to_owned(),
        ..Default::default()
    })
}

#[test]
fn a_recording_starts_only_while_connected_and_clears_the_data() {
    let mut state = State::default();
    assert!(!state.session.recording);
    state.session.inbox("a", 0.0).message(&unit());
    state.session.inbox("a", 0.0).message(&value(1_000_000_000));
    assert!(!state.session.store.has_samples());
    state.set_recording(true, false);
    assert!(!state.session.recording);

    state.set_recording(true, true);
    state.session.inbox("a", 0.0).message(&value(2_000_000_000));
    state.session.inbox("a", 0.0).message(&value(3_000_000_000));
    state.time.update(&state.session.store, 0.0);
    state.time.set_cursor(2.5);
    // stopping keeps the data, also when no longer connected
    state.set_recording(false, false);
    assert!(!state.session.recording);
    assert!(state.session.store.has_samples());

    state.set_recording(true, true);
    assert!(state.session.recording);
    assert!(!state.session.store.has_samples());
    assert_eq!(state.session.store.traces.unit("rpm"), Some("rpm"));
    assert!(state.time.is_live() && state.time.is_playing());
}

#[test]
fn the_record_button_is_disabled_until_connected() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(600.0, 60.0))
        .build_ui_state(
            |ui, (state, connected): &mut (State, bool)| {
                state.bottom_ui(ui, *connected);
            },
            (State::default(), false),
        );
    harness.run();
    harness.get_by_label_contains("Record").click();
    harness.run();
    assert!(!harness.state().0.session.recording);

    harness.state_mut().1 = true;
    harness.run();
    harness.get_by_label_contains("Record").click();
    harness.run();
    assert!(harness.state().0.session.recording);

    harness.state_mut().1 = false;
    harness.run();
    harness.get_by_label_contains("Record").click();
    harness.run();
    assert!(!harness.state().0.session.recording);
}

#[test]
fn record_and_live_are_never_inverted_at_once() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    for (connected, recording) in [(false, false), (true, false), (true, true), (false, true)] {
        let mut state = State::default();
        state.session.recording = recording;
        let harness = Harness::builder()
            .with_context_setup(blip_kit::widgets::theme::install)
            .with_size(egui::vec2(600.0, 60.0))
            .build_ui_state(
                |ui, (state, connected): &mut (State, bool)| {
                    state.bottom_ui(ui, *connected);
                },
                (state, connected),
            );
        let strong = harness.ctx.global_style().visuals.strong_text_color();
        let inverted = |label: &str| {
            let button = harness.get_by_label_contains(label).rect();
            harness
                .output()
                .shapes
                .iter()
                .any(|clipped| match &clipped.shape {
                    egui::Shape::Rect(shape) => shape.rect == button && shape.fill == strong,
                    _ => false,
                })
        };
        let case = format!("connected {connected}, recording {recording}");
        assert_eq!(inverted("Record"), connected && !recording, "{case}");
        // live from the start, so it follows while recording
        assert_eq!(inverted("Live"), recording, "{case}");
    }
}

#[test]
fn opening_a_recording_stops_recording_and_starts_afresh() {
    let mut recorded = Session::recording_from_start();
    recorded.inbox("a", 0.0).message(&value(1));
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    let mut app = App::default();
    app.state
        .session
        .inbox("old", 0.0)
        .message(&unit_of("temp"));
    app.state.session.recording = true;
    app.trace_search = "temp".to_owned();
    app.trace_scope = view::trace_selection::Scope::Checked;
    let generation = app.traces_generation;
    app.open_all(file).unwrap();
    assert!(!app.state.session.recording);
    assert!(app.state.session.store.has_samples());
    assert!(app.trace_search.is_empty());
    assert_eq!(app.trace_scope, view::trace_selection::Scope::All);
    assert_ne!(app.traces_generation, generation);
    // the unit before is gone: clearing the data, which keeps the units and
    // actions to record them again, has none of the recording file to keep
    app.state.clear_data();
    assert_eq!(app.state.session.recorder.messages(), 0);
}

#[test]
fn the_first_connection_to_open_starts_afresh_unless_recording() {
    let mut state = State::default();
    state.set_recording(true, true);
    state.session.inbox("old", 0.0).message(&unit());
    state.session.inbox("old", 0.0).message(&value(1));
    // a connection opening while recording keeps the recording going
    assert!(!state.session.first_opened());
    assert!(state.session.recording && state.session.store.has_samples());

    // nor does it drop the recording while it is unsaved
    state.set_recording(false, false);
    assert!(!state.session.first_opened());
    assert!(state.session.store.has_samples());

    state.session.mark_saved();
    assert!(state.session.first_opened());
    assert!(
        blip_kit::store::Store::all_traces(&state.session.store)
            .next()
            .is_none()
    );
    assert_eq!(state.session.recorder.messages(), 0);
    state.session.inbox("new", 0.0).message(&unit());
    // a recording starts with the unit of the new connection only, not the old one
    state.set_recording(true, true);
    assert_eq!(state.session.recorder.messages(), 1);
}

#[test]
fn starting_afresh_opens_the_branches_of_the_traces_again() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut app = App {
        layout: layout::Layout::with_plot_and_logs(),
        ..App::default()
    };
    app.layout.select_view_showing_traces();
    app.state.set_recording(true, true);
    app.state
        .session
        .inbox("a", 0.0)
        .message(&value_of("motor/rpm", 1));
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 400.0))
        .build_ui_state(|ui, app: &mut App| app.traces_panel_ui(ui), app);
    harness.run();
    assert!(harness.query_by_label_contains("rpm").is_some());

    // collapse the branch with its button left of its checkbox
    let motor = harness.get_by_label("motor").rect();
    let spacing = egui::Spacing::default();
    let x = motor.left() - spacing.item_spacing.x - spacing.indent / 2.0;
    let toggle = egui::pos2(x, motor.center().y);
    harness.hover_at(toggle);
    harness.drag_at(toggle);
    harness.drop_at(toggle);
    harness.run_steps(20);
    assert!(harness.query_by_label_contains("rpm").is_none());

    harness.state_mut().reset_traces_panel();
    harness.run();
    assert!(harness.query_by_label_contains("rpm").is_some());
}

#[test]
fn the_scope_stays_with_another_view_and_is_not_saved() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use view::trace_selection::Scope;

    // the state of an earlier version, with its two toggles, starts at All
    let app: App =
        serde_json::from_str(r#"{"compatible_only": true, "checked_only": true}"#).unwrap();
    assert_eq!(app.trace_scope, Scope::All);
    let mut app = App {
        layout: layout::Layout::with_plot_and_logs(),
        ..app
    };
    app.state.set_recording(true, true);
    app.state
        .session
        .inbox("a", 0.0)
        .message(&value_of("motor/rpm", 1));
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 400.0))
        .build_ui_state(|ui, app: &mut App| app.traces_panel_ui(ui), app);
    harness.run();
    // without a view the panel says nothing about choosing
    assert!(harness.query_by_label_contains("Select a view").is_none());
    assert!(harness.query_by_label_contains("rpm").is_some());
    harness.state_mut().trace_scope = Scope::Checked;
    for view in ["Plot 1", "Logs 1"] {
        assert!(harness.state_mut().layout.select_named(view));
        harness.run();
        assert_eq!(harness.state().trace_scope, Scope::Checked, "{view}");
    }
    harness.state_mut().reset_traces_panel();
    assert_eq!(harness.state().trace_scope, Scope::All);
}

#[test]
fn a_linked_histogram_shows_the_traces_of_the_plot_greyed() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    let saved = serde_json::from_str(
        r#"{"Group": {"name": "Motor", "kind": "Horizontal", "children": [
            {"View": {"name": "Speed", "kind": {"Plot": {"traces": ["motor/rpm"]}}}},
            {"View": {"name": "Spread", "kind": {"Distribution": {"link": 0}}}}
        ]}}"#,
    )
    .unwrap();
    let mut app = App {
        layout: layout::Layout::from_saved(saved),
        ..App::default()
    };
    assert!(app.layout.select_named("Spread"));
    app.state.set_recording(true, true);
    app.state
        .session
        .inbox("a", 0.0)
        .message(&value_of("motor/rpm", 1));
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(300.0, 400.0))
        .build_ui_state(
            |ui, app: &mut App| {
                app.layout.take_linked_traces();
                app.traces_panel_ui(ui);
            },
            app,
        );
    harness.run();
    harness.get_by_label("Shows the traces of the linked plot Speed");
    let rpm = harness.get_by(|node| {
        node.role() == egui::accesskit::Role::CheckBox
            && node.label().is_some_and(|label| label.contains("rpm"))
    });
    assert!(rpm.accesskit_node().is_disabled());
    assert_eq!(
        rpm.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
}

#[test]
fn the_connections_open_from_the_chip_and_stay_open_in_their_menus() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(|ui, app: &mut App| app.menu_ui(ui), App::default());
    harness.run();
    assert!(harness.query_by_label_contains("ws://").is_none());

    harness.get_by_label("Connections").click();
    harness.run();
    assert!(harness.query_by_label_contains("ws://").is_some());

    // the menu of a connection is part of the list, using it keeps the list open
    harness.get_by_label_contains("ws://").click_secondary();
    harness.run();
    harness.get_by_label_contains("Edit address").click();
    harness.run();
    assert!(
        harness
            .query_by_role(egui::accesskit::Role::TextInput)
            .is_some()
    );

    // a click elsewhere closes it
    let elsewhere = egui::pos2(20.0, 400.0);
    harness.hover_at(elsewhere);
    harness.drag_at(elsewhere);
    harness.drop_at(elsewhere);
    harness.run();
    assert!(harness.query_by_label_contains("ws://").is_none());
}

#[test]
fn a_recording_is_opened_across_frames_and_can_be_cancelled() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut recorded = Session::recording_from_start();
    for timestamp in 0..200_000 {
        recorded.inbox("a", 0.0).message(&value(timestamp));
    }
    let file = || files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    let ctx = Context::default();
    let mut app = App::default();
    app.state
        .session
        .inbox("old", 0.0)
        .message(&unit_of("temp"));
    app.open(file()).unwrap();
    // the data shown stays until all is read
    app.continue_opening(&ctx);
    assert!(app.opening.is_some());
    assert!(!app.state.session.store.has_samples());
    let mut frames = 1;
    while app.opening.is_some() {
        app.continue_opening(&ctx);
        frames += 1;
    }
    assert!(frames > 1);
    assert!(app.state.session.store.has_samples());
    assert_eq!(app.state.session.recorder.messages(), 200_000);

    // connecting while reading cancels it
    let mut app = App::default();
    app.open(file()).unwrap();
    app.connections.connect_first(&ctx, &mut app.state.session);
    app.continue_opening(&ctx);
    assert!(app.opening.is_none());
    assert!(!app.state.session.store.has_samples());
    assert!(app.toasts.shown()[0].1.contains("cancelled by connecting"));

    // an unsaved recording goes on until the user chose to discard it and the file is
    // read; cancelled, the data shown stays
    let mut app = App::default();
    app.state.session.recording = true;
    app.state.session.inbox("old", 0.0).message(&value(1));
    app.open(file()).unwrap();
    assert!(app.opening.is_none());
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, app: &mut App| eframe::App::ui(app, ui, &mut Frame::_new_kittest()),
            app,
        );
    harness.run_steps(2);
    harness.get_by_label("Discard").click();
    harness.run_steps(2);
    assert!(harness.state().opening.is_some());
    assert!(harness.state().state.session.recording);
    harness.state_mut().continue_opening(&ctx);
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("Opening a.blip").is_some());
    harness.get_by_label(egui_phosphor::regular::X).click();
    harness.run_steps(2);
    assert!(harness.state().opening.is_none());
    assert!(harness.state().state.session.recording);
    assert!(harness.state().state.session.store.has_samples());
}

/// An app with an unsaved recording of one sample, stopped.
fn unsaved() -> App {
    let mut app = App::default();
    app.state.set_recording(true, true);
    app.state.session.inbox("a", 0.0).message(&value(1));
    app.state.set_recording(false, false);
    assert!(app.is_unsaved());
    app
}

/// A harness showing all of `app`.
fn whole(app: App) -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(1000.0, 600.0))
        .build_ui_state(
            |ui, app: &mut App| eframe::App::ui(app, ui, &mut Frame::_new_kittest()),
            app,
        )
}

#[test]
fn clearing_asks_before_it_drops_an_unsaved_recording() {
    use egui_kittest::kittest::Queryable;

    let mut harness = whole(unsaved());
    harness.state_mut().ask(Asked::Clear);
    harness.run_steps(2);
    assert!(harness.query_by_label(DISCARD_QUESTION).is_some());
    // Escape cancels
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(harness.query_by_label(DISCARD_QUESTION).is_none());
    assert!(harness.state().state.session.store.has_samples());

    harness.state_mut().ask(Asked::Clear);
    harness.run_steps(2);
    harness.get_by_label("Cancel").click();
    harness.run_steps(2);
    assert!(harness.state().asked.is_none());
    assert!(harness.state().state.session.store.has_samples());

    harness.state_mut().ask(Asked::Clear);
    harness.run_steps(2);
    harness.get_by_label("Discard").click();
    harness.run_steps(2);
    assert!(!harness.state().state.session.store.has_samples());

    // Enter discards too
    let mut harness = whole(unsaved());
    harness.state_mut().ask(Asked::Clear);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().asked.is_none());
    assert!(!harness.state().state.session.store.has_samples());

    // with nothing unsaved, nothing is asked
    let mut app = unsaved();
    app.state.session.mark_saved();
    app.ask(Asked::Clear);
    assert!(app.asked.is_none());
    assert!(!app.state.session.store.has_samples());
}

#[test]
fn record_asks_before_it_drops_an_unsaved_recording() {
    let mut app = unsaved();
    // connected, starting would clear the data: it waits for the answer
    assert!(app.state.toggle_recording(true));
    assert!(!app.state.session.recording);
    assert!(app.state.session.store.has_samples());
    // stopping never asks
    app.state.session.mark_saved();
    assert!(!app.state.toggle_recording(true));
    assert!(app.state.session.recording);
    assert!(!app.state.toggle_recording(true));
    assert!(!app.state.session.recording);
}

#[test]
fn the_record_key_asks_like_the_button() {
    let mut harness = whole(unsaved());
    harness.run();
    // not connected, R starts nothing and asks nothing
    harness.key_press(Key::R);
    harness.run();
    assert!(harness.state().asked.is_none());
    assert!(!harness.state().state.session.recording);
}

#[test]
fn shortcuts_wait_while_a_question_is_open() {
    use egui_kittest::kittest::Queryable;

    let mut harness = whole(unsaved());
    harness.state_mut().ask(Asked::Clear);
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(2);
    assert!(harness.state().toasts.shown().is_empty());
    assert!(harness.query_by_label(DISCARD_QUESTION).is_some());
}

#[test]
fn saving_nothing_tells_so() {
    let mut harness = whole(App::default());
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    let shown = harness.state().toasts.shown();
    assert_eq!(shown, [(toasts::Level::Info, "Nothing recorded to save")]);
}

#[test]
fn an_opened_recording_is_named_in_the_chip_until_other_data_replaces_it() {
    use egui_kittest::kittest::Queryable;

    let mut recorded = Session::recording_from_start();
    recorded.inbox("a", 0.0).message(&value(1));
    let file = files::File {
        name: "/home/me/runs/a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    let mut app = App::default();
    app.open_all(file).unwrap();
    assert_eq!(app.opened.as_deref(), Some("a.blip"));
    let mut harness = menu_bar(app);
    harness.run();
    assert!(harness.query_by_label("a.blip").is_some());
    assert!(harness.query_by_label("Not connected").is_none());

    harness.state_mut().ask(Asked::Clear);
    harness.run();
    assert!(harness.query_by_label("Not connected").is_some());
}

/// A harness showing the menu bar of `app`.
fn menu_bar(app: App) -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(1000.0, 60.0))
        .build_ui_state(|ui, app: &mut App| app.menu_ui(ui), app)
}

#[test]
fn file_names_drop_their_folders() {
    assert_eq!(file_name("/home/me/a.blip"), "a.blip");
    assert_eq!(file_name("C:\\runs\\a.blip"), "a.blip");
    assert_eq!(file_name("a.blip"), "a.blip");
    assert_eq!(shortened("a.blip", 32), "a.blip");
    assert_eq!(shortened("abcdef", 4), "abc…");
}

#[test]
fn a_recording_opened_in_part_is_toasted() {
    let mut recorded = Session::recording_from_start();
    for timestamp in 0..1000 {
        recorded.inbox("a", 0.0).message(&value(timestamp));
    }
    let mut bytes = recorded.recorder.to_file();
    bytes.truncate(bytes.len() / 2);
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes,
    };
    let mut app = App::default();
    app.open_all(file).unwrap();
    let shown = app.toasts.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, toasts::Level::Warning);
    assert!(shown[0].1.starts_with("a.blip was opened up to message"));
}

fn addresses(app: &App) -> Vec<String> {
    (app.connections.saved().into_iter())
        .map(|connection| connection.address)
        .collect()
}

fn has_views(app: &App) -> bool {
    app.layout.to_saved().is_some()
}

#[test]
fn switching_presets_keeps_the_layout_and_connections_of_each() {
    let ctx = Context::default();
    let mut app = App::default();
    app.layout.add_view(view::ViewType::Plot);
    app.connections.set_saved(
        vec![connections::Connection {
            name: "bench".to_owned(),
            address: "ws://bench:3000/ws/outpost".to_owned(),
        }],
        &mut app.state.session,
    );
    let new = |name: &str, from| presets::Action::New {
        name: name.to_owned(),
        from,
    };
    app.apply_preset(new("Preset 1", None), &ctx);
    assert!(!has_views(&app));
    assert_eq!(addresses(&app), ["ws://127.0.0.1:3000/ws/outpost"]);

    app.apply_preset(presets::Action::Switch(0), &ctx);
    assert!(has_views(&app));
    assert_eq!(addresses(&app), ["ws://bench:3000/ws/outpost"]);

    // a copy has the same, deleting it shows the one after it, else before
    app.apply_preset(new("Default copy", Some(0)), &ctx);
    assert_eq!(app.presets.active().name, "Default copy");
    assert!(has_views(&app));
    app.apply_preset(presets::Action::Delete, &ctx);
    assert_eq!(app.presets.active().name, "Preset 1");
    assert!(!has_views(&app));
}

#[test]
fn add_view_in_the_view_menu_lists_the_view_types_and_adds_the_one_chosen() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(|ui, app: &mut App| app.menu_ui(ui), App::default());
    harness.run();
    harness.get_by_label("View").click();
    harness.run();
    harness.get_by_label_contains("Add view").hover();
    harness.run();
    for view_type in view::ViewType::all() {
        harness.get_by_label(&format!("{} {}", view_type.icon(), view_type.name()));
    }
    let xy = view::ViewType::Xy;
    harness
        .get_by_label(&format!("{} {}", xy.icon(), xy.name()))
        .click();
    harness.run();
    let selected = harness.state_mut().layout.selected_view_mut();
    assert_eq!(selected.map(|view| view.view_type()), Some(xy));
}

#[test]
fn the_view_menu_hides_the_panels_and_chooses_the_theme() {
    use egui_kittest::kittest::Queryable;
    use egui_phosphor::regular::MOON;

    let mut harness = menu_bar(App::default());
    harness.set_size(egui::vec2(900.0, 500.0));
    for (item, left, right) in [
        ("Traces panel", true, false),
        ("Properties panel", true, true),
        ("Traces panel", false, true),
    ] {
        harness.run();
        harness.get_by_label("View").click();
        harness.run();
        harness.get_by_label(item).click();
        harness.run();
        let app = harness.state();
        assert_eq!(
            (app.left_collapsed, app.right_collapsed),
            (left, right),
            "{item}"
        );
    }
    harness.get_by_label("View").click();
    harness.run();
    harness.get_by_label(&format!("{MOON} Dark theme")).click();
    harness.run();
    let preference = harness.ctx.options(|options| options.theme_preference);
    assert_eq!(preference, egui::ThemePreference::Dark);
}

#[test]
fn a_presets_file_is_imported_as_chosen_in_its_dialog() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut source = App::default();
    source.layout.add_view(view::ViewType::Logs);
    source.store_preset();
    let mut other = presets::Presets::default();
    other.add_new("Preset 1".to_owned(), None);
    let mut bytes = source.presets.export(&[0]);
    // a file with the default preset, which replaces the active one, and another
    let mut file: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let new = serde_json::from_slice::<serde_json::Value>(&other.export(&[1])).unwrap();
    file["presets"]
        .as_array_mut()
        .unwrap()
        .push(new["presets"][0].clone());
    bytes = serde_json::to_vec(&file).unwrap();

    let mut app = App::default();
    let file = files::File {
        name: "presets.json".to_owned(),
        bytes,
    };
    app.open(file).unwrap();
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(
            |ui, app: &mut App| eframe::App::ui(app, ui, &mut Frame::_new_kittest()),
            app,
        );
    harness.run();
    assert!(
        harness
            .query_by_label_contains("replaces the existing one")
            .is_some()
    );
    harness.get_by_label("Import and replace").click();
    harness.run();
    let app = harness.state();
    assert!(!app.presets.has_dialog());
    assert!(has_views(app));
    assert_eq!(app.presets.active().name, "Default");
    assert_eq!(app.presets.names(), ["Default", "Preset 1"]);
}

#[test]
fn presets_are_not_switched_while_recording() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut app = App::default();
    let new = presets::Action::New {
        name: "Preset 1".to_owned(),
        from: None,
    };
    app.apply_preset(new, &Context::default());
    app.state.session.recording = true;
    let mut harness = Harness::builder()
        .with_context_setup(blip_kit::widgets::theme::install)
        .with_size(egui::vec2(900.0, 500.0))
        .build_ui_state(|ui, app: &mut App| app.menu_ui(ui), app);
    harness.run();
    harness.get_by_label("Presets: Preset 1").click();
    harness.run();
    harness.get_by_label("Default").click();
    harness.run();
    assert_eq!(harness.state().presets.active().name, "Preset 1");
}

/// The layout of `app` in its saved form, to compare.
fn saved_layout(app: &App) -> String {
    serde_json::to_string(&app.layout.to_saved()).unwrap()
}

/// An app with a saved recording of samples over ten seconds, shown paused before its
/// end, and a plot and a log view, the plot selected.
fn recorded() -> App {
    let mut app = App {
        layout: layout::Layout::with_plot_and_logs(),
        ..App::default()
    };
    app.layout.select_view_showing_traces();
    app.state.set_recording(true, true);
    for second in 0..=10 {
        app.state
            .session
            .inbox("a", 0.0)
            .message(&value(second * 1_000_000_000));
    }
    app.state.set_recording(false, false);
    app.state.session.mark_saved();
    // a pan pauses the window before the end
    app.state.time.update(&app.state.session.store, 0.0);
    app.state.time.pan_zoom(0.0, 2.0);
    app.state.time.pan_zoom(1.0, 3.0);
    assert!(!app.state.time.is_playing());
    app
}

#[test]
fn space_plays_and_pauses() {
    let mut harness = whole(recorded());
    harness.run();
    // playing repaints all the time
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert!(harness.state().state.time.is_playing());
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert!(!harness.state().state.time.is_playing());
}

#[test]
fn escape_releases_the_cursor_once_the_connections_are_closed() {
    let mut harness = whole(recorded());
    harness.state_mut().state.time.set_cursor(2.0);
    harness.state_mut().connections_shown = true;
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().connections_shown);
    assert!(harness.state().state.time.cursor_is_set());
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().state.time.cursor_is_set());
}

#[test]
fn delete_deletes_the_selected_view_until_undone_from_its_toast() {
    use egui_kittest::kittest::Queryable;

    let mut harness = whole(recorded());
    harness.run();
    let before = saved_layout(harness.state());
    harness.key_press(Key::Delete);
    harness.run_steps(2);
    assert_ne!(saved_layout(harness.state()), before);
    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(saved_layout(harness.state()), before);
}

#[test]
fn no_shortcut_fires_while_a_text_field_has_the_focus() {
    let mut harness = whole(recorded());
    harness.state_mut().state.time.set_cursor(2.0);
    harness.run();
    let before = saved_layout(harness.state());
    // the search of the traces
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run_steps(2);
    assert!(harness.ctx.text_edit_focused());
    for key in [Key::Space, Key::Delete] {
        harness.key_press(key);
        harness.run_steps(2);
    }
    assert!(!harness.state().state.time.is_playing());
    assert_eq!(saved_layout(harness.state()), before);
    // Escape leaves the field, and only the next one releases the cursor
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.ctx.text_edit_focused());
    assert!(harness.state().state.time.cursor_is_set());
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().state.time.cursor_is_set());
}

#[test]
fn delete_waits_while_a_menu_is_open() {
    use egui_kittest::kittest::Queryable;

    let mut harness = whole(recorded());
    harness.run();
    let before = saved_layout(harness.state());
    harness.get_by_label("File").click();
    harness.run_steps(2);
    harness.key_press(Key::Delete);
    harness.run_steps(2);
    assert_eq!(saved_layout(harness.state()), before);
}

#[test]
fn recording_cancels_a_recording_being_opened() {
    let mut recorded = Session::recording_from_start();
    recorded.inbox("a", 0.0).message(&value(1));
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    };
    let mut app = App::default();
    app.open(file).unwrap();
    assert!(app.opening.is_some());
    // nothing started
    app.recording_started(false);
    assert!(app.opening.is_some());
    app.state.set_recording(true, true);
    app.recording_started(false);
    assert!(app.opening.is_none());
    assert!(app.toasts.shown()[0].1.contains("cancelled by recording"));
    // a recording that went on stays apart from the opening
    let mut app = App::default();
    app.state.set_recording(true, true);
    app.open(files::File {
        name: "a.blip".to_owned(),
        bytes: recorded.recorder.to_file(),
    })
    .unwrap();
    app.recording_started(true);
    assert!(app.opening.is_some());
}

#[test]
fn only_the_last_delete_offers_to_be_undone() {
    use egui_kittest::kittest::Queryable;

    let mut harness = whole(recorded());
    harness.run();
    let before = saved_layout(harness.state());
    harness.key_press(Key::Delete);
    harness.run_steps(2);
    let one_deleted = saved_layout(harness.state());
    harness.state_mut().layout.clear();
    harness.run_steps(2);
    // the toast of the first delete is gone
    assert_eq!(harness.query_all_by_label("Undo").count(), 1);
    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(saved_layout(harness.state()), one_deleted);
    assert_ne!(saved_layout(harness.state()), before);
    assert!(harness.query_by_label("Undo").is_none());
}

#[test]
fn a_cancelled_quit_asks_the_question_before_it_again() {
    use egui_kittest::kittest::Queryable;

    let mut app = unsaved();
    app.asked = Some(Asked::Quit);
    app.asked_before_quit = Some(Asked::Clear);
    let mut harness = whole(app);
    harness.run_steps(2);
    harness.get_by_label("Cancel").click();
    harness.run_steps(2);
    assert!(matches!(harness.state().asked, Some(Asked::Clear)));
    assert!(harness.query_by_label(DISCARD_QUESTION).is_some());
}

#[test]
fn a_reopened_recording_is_saved_as_it_was_opened() {
    // a file of version 2: the header, then each message after the name of its source
    let mut bytes = vec![0xa2, 0x66];
    bytes.extend(b"format");
    bytes.push(0x6e);
    bytes.extend(b"blip recording");
    bytes.push(0x67);
    bytes.extend(b"version");
    bytes.push(0x02);
    bytes.extend(serde_cbor_2::to_vec(&"a").unwrap());
    bytes.extend(serde_cbor_2::to_vec(&value(1)).unwrap());
    bytes.extend(serde_cbor_2::to_vec(&value(2)).unwrap());

    let mut app = App::default();
    app.open_all(files::File {
        name: "a.blip".to_owned(),
        bytes: bytes.clone(),
    })
    .unwrap();
    assert!(app.state.session.store.has_samples());
    assert_eq!(app.state.session.recorder.to_file(), bytes);
}

#[test]
fn a_connection_that_cannot_connect_is_toasted_with_its_address() {
    let ctx = Context::default();
    let mut app = App::default();
    app.connections.set_saved(
        vec![connections::Connection {
            name: "x".to_owned(),
            address: "ws://127.0.0.1:1/x".to_owned(),
        }],
        &mut app.state.session,
    );
    app.connections.connect_first(&ctx, &mut app.state.session);
    let start = std::time::Instant::now();
    while app.toasts.shown().is_empty() && start.elapsed().as_secs() < 5 {
        eframe::App::logic(&mut app, &ctx, &mut Frame::_new_kittest());
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let shown = app.toasts.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, toasts::Level::Error);
    assert!(
        shown[0]
            .1
            .starts_with("Cannot connect to ws://127.0.0.1:1/x: "),
        "{shown:?}"
    );
    assert!(app.connections.is_idle());
    assert!(app.state.session.open_sources().is_empty());
}

#[test]
fn starting_with_a_layout_and_a_recording_shows_it() {
    const S: u64 = 1_000_000_000;
    let mut recorded = Session::recording_from_start();
    for t in 0..=2 {
        recorded.inbox("a", 0.0).message(&value_of("sine", t * S));
    }
    let layout = presets::read(
        "layout.json",
        br#"{"version": 3, "presets": [{"name": "Default",
            "connections": [{"name": "sim", "address": "ws://127.0.0.1:9/ws"}],
            "layout": {"View": {"name": "Sine", "kind": {"Plot": {"traces": ["sine"]}}}}},
            {"name": "Agent 2"}]}"#,
    )
    .unwrap();
    for (with_layout, with_recording) in [(true, true), (true, false), (false, true)] {
        let mut app = App::default();
        app.presets.import(
            presets::read("k", br#"{"version": 3, "presets": [{"name": "Bench"}]}"#).unwrap(),
        );
        let opening = opening::Opening::new("sine.blip".to_owned(), recorded.recorder.to_file());
        let before = addresses(&app);
        app.start(Start {
            layout: with_layout.then(|| layout.clone()),
            recording: with_recording.then(|| opening.unwrap()),
        });
        let names = if with_layout {
            vec!["Default", "Bench", "Agent 2"]
        } else {
            vec!["Default", "Bench"]
        };
        assert_eq!(app.presets.names(), names);
        assert_eq!(app.presets.active().name, "Default");
        assert_eq!(has_views(&app), with_layout);
        let expected = if with_layout {
            vec!["ws://127.0.0.1:9/ws".to_owned()]
        } else {
            before.clone()
        };
        assert_eq!(addresses(&app), expected);
        assert!(app.connections.is_idle());
        assert!(!app.state.session.store.has_samples());
        if let Some(mut opening) = app.opening.take() {
            while !opening.read_while(|| true) {}
            app.show_opened(opening);
            assert!(model::Store::all_traces(&app.state.session.store).any(|t| t.path == "sine"));
            assert_eq!(app.opened.as_deref(), Some("sine.blip"));
        }
        assert_eq!(app.opened.is_some(), with_recording);
    }
}

#[test]
fn blip_names_no_accent() {
    // the chrome is grey: the accent tokens of blip-kit are for other applications
    let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("sources") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.file_name().is_some_and(|name| name != "tests.rs") {
                let source = std::fs::read_to_string(&path).expect("source");
                assert!(!source.contains("accent"), "{}", path.display());
            }
        }
    }
}

#[test]
fn the_centre_pane_has_the_same_gap_on_all_sides() {
    let mut alone = layout::Layout::default();
    alone.add_view(view::ViewType::Plot);
    // a view alone, a card, and a group of tabs, a frame
    for layout in [alone, layout::Layout::with_plot_and_logs()] {
        let mut harness = whole(App {
            layout,
            ..App::default()
        });
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        let rects: Vec<_> = (harness.output().shapes.iter())
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(shape) => Some(shape),
                _ => None,
            })
            .collect();
        let centre = (rects.iter())
            .filter(|shape| shape.fill == tokens.canvas)
            .map(|shape| shape.rect)
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the centre pane");
        // the views by their fill, the frames of tab groups by their edge
        let frame = egui::Stroke::new(1.0, tokens.border_strong);
        let layout = (rects.iter())
            .filter(|shape| shape.fill == tokens.card || shape.stroke == frame)
            .filter(|shape| centre.contains_rect(shape.rect))
            .fold(egui::Rect::NOTHING, |around, shape| {
                around.union(shape.rect)
            });
        let gaps = [
            layout.top() - centre.top(),
            layout.left() - centre.left(),
            centre.bottom() - layout.bottom(),
            centre.right() - layout.right(),
        ];
        let equal = gaps.iter().all(|gap| (gap - theme::GAP).abs() < 0.5);
        assert!(equal, "{gaps:?}");
    }
}

/// The rects painted in the last frame of `harness`.
fn painted_rects<State>(
    harness: &egui_kittest::Harness<'_, State>,
) -> Vec<egui::epaint::RectShape> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_bars_and_panes_are_told_apart_by_their_fills_without_lines() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for collapsed in [false, true] {
            let mut harness = whole(App {
                left_collapsed: collapsed,
                right_collapsed: collapsed,
                ..App::default()
            });
            harness.ctx.set_theme(theme);
            harness.run();
            let case = format!("{theme:?}, collapsed {collapsed}");
            let visuals = harness.ctx.global_style().visuals.clone();
            let tokens = visuals.tokens();
            let rects = painted_rects(&harness);
            let filled = |fill: egui::Color32, at: &dyn Fn(egui::Rect) -> bool| {
                (rects.iter())
                    .filter(|shape| shape.fill == fill && at(shape.rect))
                    .map(|shape| shape.rect)
                    .collect::<Vec<_>>()
            };
            // the harness leaves a margin around the app
            let app = (rects.iter())
                .map(|shape| shape.rect)
                .max_by(|a, b| a.area().total_cmp(&b.area()))
                .expect("the app");
            let band = filled(tokens.band, &|rect| {
                rect.top() == app.top() && rect.x_range() == app.x_range()
            });
            let bottom = filled(visuals.panel_fill, &|rect| {
                // the bar lies on the bottom of the app, give or take its rounding
                rect != app
                    && (rect.bottom() - app.bottom()).abs() < 1.0
                    && rect.x_range() == app.x_range()
            });
            let (&[band], &[bottom]) = (&band[..], &bottom[..]) else {
                panic!("{case}: the band {band:?} and the bottom bar {bottom:?}");
            };
            let panes = filled(visuals.panel_fill, &|rect| {
                (rect.left() == app.left() || rect.right() == app.right())
                    && rect.top() == band.bottom()
                    && rect.bottom() == bottom.top()
            });
            assert_eq!(panes.len(), if collapsed { 0 } else { 2 }, "{case}");
            let track = filled(tokens.canvas, &|rect| bottom.contains_rect(rect));
            assert!(!track.is_empty(), "{case}");

            // no line along the band, the bottom bar or a pane, as their separators were
            let lines: Vec<_> = (harness.output().shapes.iter())
                .filter_map(|clipped| match clipped.shape {
                    egui::Shape::LineSegment { points, .. } => Some(points),
                    _ => None,
                })
                .collect();
            let along = |edge: [egui::Pos2; 2]| {
                let length = edge[0].distance(edge[1]);
                lines.iter().any(|line| {
                    line.iter().all(|point| {
                        let to_edge = egui::Rect::from_two_pos(edge[0], edge[1]).expand(1.0);
                        to_edge.contains(*point)
                    }) && line[0].distance(line[1]) > length / 2.0
                })
            };
            let mut edges = vec![
                [band.left_bottom(), band.right_bottom()],
                [bottom.left_top(), bottom.right_top()],
            ];
            for pane in &panes {
                edges.push([pane.left_top(), pane.left_bottom()]);
                edges.push([pane.right_top(), pane.right_bottom()]);
            }
            for edge in edges {
                assert!(!along(edge), "{case}: a line along {edge:?}");
            }
        }
    }
}

#[test]
fn menu_entries_on_the_band_take_the_hover_fill_and_the_pressed_one() {
    use egui_kittest::kittest::Queryable;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = whole(App::default());
        harness.ctx.set_theme(theme);
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        let file = harness.get_by_label("File");
        let center = file.rect().center();
        file.hover();
        harness.run();
        let fill_under = |harness: &egui_kittest::Harness<'_, App>| {
            (painted_rects(harness).into_iter())
                .filter(|shape| shape.rect.contains(center) && shape.rect.height() < 40.0)
                .map(|shape| shape.fill)
                .collect::<Vec<_>>()
        };
        assert_eq!(fill_under(&harness), [tokens.hover], "{theme:?}");
        harness.event(egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
        assert_eq!(fill_under(&harness), [tokens.pressed], "{theme:?}");
    }
}

#[test]
fn an_open_menu_on_the_band_takes_the_chosen_fill_without_an_edge() {
    use egui_kittest::kittest::Queryable;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = whole(App::default());
        harness.ctx.set_theme(theme);
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        let file = harness.get_by_label("File");
        let center = file.rect().center();
        file.click();
        harness.run();
        harness.event(egui::Event::PointerMoved(egui::pos2(500.0, 400.0)));
        harness.run();
        let under = (painted_rects(&harness).into_iter())
            .filter(|shape| shape.rect.contains(center) && shape.rect.height() < 40.0)
            .map(|shape| (shape.fill, shape.stroke.is_empty()))
            .collect::<Vec<_>>();
        assert_eq!(under, [(tokens.selected, true)], "{theme:?}");
    }
}

#[test]
fn the_controls_of_the_band_and_record_are_fills_without_an_edge() {
    use egui_kittest::kittest::Queryable;
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = whole(App::default());
        harness.ctx.set_theme(theme);
        harness.run();
        let tokens = harness.ctx.global_style().visuals.tokens();
        // no frame on the band has an edge
        let rects = painted_rects(&harness);
        let band = (rects.iter())
            .find(|shape| shape.fill == tokens.band)
            .expect("the band")
            .rect;
        let on = |within: egui::Rect| {
            (rects.iter())
                .filter(move |shape| shape.rect != band && within.contains_rect(shape.rect))
                .collect::<Vec<_>>()
        };
        let edged: Vec<_> = (on(band).into_iter())
            .filter(|shape| shape.rect.height() >= theme::CONTROL_HEIGHT - 1.0)
            .filter(|shape| !shape.stroke.is_empty())
            .collect();
        assert!(edged.is_empty(), "{theme:?}: {edged:?}");
        let chip = on(harness.get_by_label("Connections").rect().expand(1.0));
        assert!(
            chip.len() == 1 && chip[0].stroke.is_empty(),
            "{theme:?}: {chip:?}"
        );
        // nor has Record at rest, in the bottom bar
        let record = harness.get_by_label_contains("Record").rect();
        let record = on(record.expand(1.0));
        assert!(!record.is_empty(), "{theme:?}");
        assert!(
            record.iter().all(|shape| shape.stroke.is_empty()),
            "{theme:?}"
        );
    }
}

#[test]
fn the_memory_limit_is_saved_with_the_state_and_not_in_presets() {
    let default = model::MemoryStore::DEFAULT_MEMORY_LIMIT;
    let mut app = App::default();
    assert_eq!(app.memory_limit, MemoryLimit(default));
    assert_eq!(app.state.session.store.memory_limit(), default);

    app.set_memory_limit(8 << 30);
    assert_eq!(app.state.session.store.memory_limit(), 8 << 30);
    let json = serde_json::to_string(&app).unwrap();
    let loaded: App = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.memory_limit, MemoryLimit(8 << 30));
    let old: App = serde_json::from_str("{}").unwrap();
    assert_eq!(old.memory_limit, MemoryLimit(default));

    assert!(!saved_layout(&app).contains("memory"));
    let file = app.presets.export(&[0]);
    assert!(!String::from_utf8(file).unwrap().contains("memory"));
    let ctx = Context::default();
    let new = presets::Action::New {
        name: "Preset 1".to_owned(),
        from: None,
    };
    app.apply_preset(new, &ctx);
    app.apply_preset(presets::Action::Switch(0), &ctx);
    assert_eq!(app.memory_limit, MemoryLimit(8 << 30));
}

#[test]
fn a_lower_limit_drops_at_once_without_asking() {
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(MEMORY_SIZES, [1 << 30, 2 << 30, 4 << 30, 8 << 30, 16 << 30]);
    let mut app = App::default();
    app.state.set_recording(true, true);
    for i in 0..100_000 {
        app.state
            .session
            .inbox("a", 0.0)
            .message(&value(i * 1_000_000));
    }
    assert!(app.state.session.store.dropped_before().is_none());
    app.set_memory_limit(1 << 20);
    assert!(app.state.session.store.dropped_before().is_some());
    assert!(app.state.session.store.memory_used() <= 1 << 20);
    assert!(app.asked.is_none());
}

/// The rect of the chip with the label `label` in the menu bar of `harness`.
fn chip_rect(harness: &egui_kittest::Harness<'_, App>, label: &str) -> egui::Rect {
    use egui_kittest::kittest::Queryable;
    harness.get_by_label(label).rect()
}

#[test]
fn the_gauge_sits_left_of_the_connections_chip() {
    use egui_kittest::kittest::Queryable;
    let first = if cfg!(target_arch = "wasm32") {
        "2"
    } else {
        "4"
    };
    for (app, text) in [
        (App::default(), format!("0.0 / {first} GB")),
        (recorded(), String::new()),
    ] {
        let mut harness = menu_bar(app);
        harness.run();
        if !text.is_empty() {
            harness.get_by_label(&text);
        }
        let (memory, connections) = (
            chip_rect(&harness, "Memory"),
            chip_rect(&harness, "Connections"),
        );
        assert!((memory.right() + theme::GAP_MEDIUM - connections.left()).abs() <= 0.5);
        assert!((memory.center().y - connections.center().y).abs() <= 0.5);
    }
    let mut harness = menu_bar(App::default());
    harness.run();
    harness.get_by_label("Memory").click();
    harness.run();
    harness.get_by_label("8 GB").click();
    harness.run();
    assert_eq!(harness.state().memory_limit, MemoryLimit(8 << 30));
    assert_eq!(harness.state().state.session.store.memory_limit(), 8 << 30);
}

/// An app that opened a recording of 200 000 samples, 1 ms apart, with a limit far
/// below its size, and the bytes of the file.
fn opened_over_the_limit(samples: u64) -> (App, Vec<u8>) {
    let mut recorded = Session::recording_from_start();
    for i in 0..samples {
        recorded.inbox("a", 0.0).message(&value(i * 1_000_000));
    }
    let bytes = recorded.recorder.to_file();
    let mut app = App::default();
    app.set_memory_limit(1 << 18);
    let file = files::File {
        name: "a.blip".to_owned(),
        bytes: bytes.clone(),
    };
    app.open_all(file).unwrap();
    (app, bytes)
}

#[test]
fn a_recording_larger_than_the_limit_opens_with_its_end_and_warns_once() {
    use egui_kittest::kittest::Queryable;
    let (app, bytes) = opened_over_the_limit(200_000);
    let store = &app.state.session.store;
    assert!(store.dropped_before().is_some());
    let (first, last) = store.time_span().unwrap();
    assert_eq!(last, 199_999_000_000);
    assert!(first > 0);
    assert_eq!(app.state.session.recorder.messages(), 200_000);
    assert_eq!(app.state.session.recorder.to_file(), bytes);
    let from = store.time_base().unwrap_or_default().format(first, 0);
    let text = format!("Only the newest part fits the memory limit: shown from {from}.");
    let shown = |app: &App| {
        (app.toasts.shown().iter())
            .filter(|(level, _)| *level == toasts::Level::Warning)
            .map(|(_, text)| text.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(&app), std::slice::from_ref(&text));
    let mut harness = menu_bar(app);
    harness.run_steps(3);
    assert_eq!(shown(harness.state()), [text]);
    harness.get_by_label("Memory").click();
    harness.run();
    harness.get_by_label_contains("Kept since");

    let (small, _) = opened_over_the_limit(1000);
    assert!(small.state.session.store.dropped_before().is_none());
    assert!(small.toasts.shown().is_empty());
}

#[test]
fn blip_starts_with_a_connection_to_an_outpost_with_its_defaults() {
    let outpost = connections::Connection {
        name: "outpost".to_owned(),
        address: "ws://127.0.0.1:3000/ws/outpost".to_owned(),
    };
    // without kept presets, and without a storage
    let presets = presets::Presets::default();
    assert_eq!(presets.active().connections, std::slice::from_ref(&outpost));
    assert_eq!(App::default().connections.saved(), [outpost]);
}

#[test]
fn the_chip_names_the_open_connection_or_counts_them_with_the_rate() {
    use egui_kittest::kittest::Queryable;

    let open = connections::Status::Open { problem: false };
    for (names, status, rate, text, rate_text) in [
        (
            &["bench"][..],
            open,
            Some(1234.4),
            "bench",
            Some("1\u{202f}234 msg/s"),
        ),
        (
            &["bench", "rig"],
            open,
            Some(7.0),
            "2 connections",
            Some("7 msg/s"),
        ),
        (&["bench"], open, None, "bench", None),
        (
            &[],
            connections::Status::None,
            Some(7.0),
            "Not connected",
            None,
        ),
    ] {
        let names: HashSet<String> = names.iter().map(|name| name.to_string()).collect();
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(blip_kit::widgets::theme::install)
            .with_size(egui::vec2(400.0, 60.0))
            .build_ui(move |ui| {
                let shown = Shown {
                    connecting: false,
                    opened: None,
                };
                status_chip(ui, &names, &[], status, rate, shown);
            });
        harness.run();
        assert!(harness.query_by_label(text).is_some(), "{text}");
        match rate_text {
            Some(rate_text) => assert!(harness.query_by_label(rate_text).is_some(), "{text}"),
            None => assert!(harness.query_by_label_contains("msg/s").is_none(), "{text}"),
        }
    }
}

#[test]
fn the_collapsed_panels_are_saved_with_the_state_and_not_in_presets() {
    for (left, right) in [(true, false), (false, true)] {
        let mut app = App {
            left_collapsed: left,
            right_collapsed: right,
            ..App::default()
        };
        let json = serde_json::to_string(&app).unwrap();
        let loaded: App = serde_json::from_str(&json).unwrap();
        assert_eq!(
            (loaded.left_collapsed, loaded.right_collapsed),
            (left, right)
        );

        assert!(!saved_layout(&app).contains("collapsed"));
        let file = app.presets.export(&[0]);
        assert!(!String::from_utf8(file).unwrap().contains("collapsed"));
        let ctx = Context::default();
        let new = presets::Action::New {
            name: "Preset 1".to_owned(),
            from: None,
        };
        app.apply_preset(new, &ctx);
        app.apply_preset(presets::Action::Switch(0), &ctx);
        assert_eq!((app.left_collapsed, app.right_collapsed), (left, right));
    }
}

#[test]
fn dragging_the_edge_of_a_panel_past_its_smallest_size_collapses_it() {
    use egui_kittest::kittest::Queryable;

    for left in [true, false] {
        let mut harness = whole(App::default());
        harness.run();
        // the resize handles of the traces panel, at the left, and the properties panel
        let mut edges: Vec<egui::Pos2> = (harness.get_all_by_label("Resize panel"))
            .map(|handle| handle.rect().center())
            .collect();
        edges.sort_by(|a, b| a.x.total_cmp(&b.x));
        let (edge, outward) = if left {
            (edges[0], -1.0)
        } else {
            (edges[edges.len() - 1], 1.0)
        };
        // towards the outer edge of the panel, past its smallest size
        let to = edge + egui::vec2(outward * 200.0, 0.0);
        harness.drag_at(edge);
        harness.run();
        harness.hover_at(edge + egui::vec2(outward * 100.0, 0.0));
        harness.run();
        harness.hover_at(to);
        harness.run();
        harness.drop_at(to);
        harness.run();
        let app = harness.state();
        assert_eq!((app.left_collapsed, app.right_collapsed), (left, !left));
    }
}
