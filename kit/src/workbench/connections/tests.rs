use super::*;
use crate::store::testing::{FakeTarget, action, block, frame, hello, record, sample};
use crate::widgets::testing::harness_builder;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn connections(addresses: &[&str]) -> Connections {
    let mut connections = Connections {
        connections: vec![],
        ..Default::default()
    };
    for address in addresses {
        connections.set_address(Edited::New, address, &mut Session::default());
    }
    connections
}

fn names(connections: &Connections) -> Vec<&str> {
    connections
        .connections
        .iter()
        .map(|c| c.name.as_str())
        .collect()
}

fn failure(reason: &str, lost: bool) -> Failure {
    Failure {
        reason: reason.to_owned(),
        lost,
    }
}

fn addresses(connections: &Connections) -> Vec<&str> {
    connections
        .connections
        .iter()
        .map(|c| c.address.as_str())
        .collect()
}

#[test]
fn connections_of_a_preset_keep_their_addresses_and_names_apart() {
    // verifies REQ_PRESETS
    let connection = |name: &str, address: &str| Connection {
        name: name.to_owned(),
        address: address.to_owned(),
    };
    let mut connections = Connections::default();
    connections.set_saved(
        vec![
            connection("a", " ws://a "),
            connection("b", "ws://a"),
            connection("a", "ws://b"),
            connection("c", " "),
        ],
        &mut Session::default(),
    );
    assert_eq!(names(&connections), ["a", ""]);
    assert_eq!(addresses(&connections), ["ws://a", "ws://b"]);
    assert_eq!(connections.saved().len(), 2);
}

#[test]
fn connections_are_named_after_their_address() {
    // verifies REQ_CONN_LIST
    let connections = connections(&["ws://a/ws/outpost", "ws://b/ws/outpost", "ws://c/robby"]);
    assert_eq!(names(&connections), ["outpost", "outpost 2", "robby"]);
}

#[test]
fn names_differ_unless_they_are_empty() {
    // verifies REQ_CONN_EDIT
    let mut connections = connections(&["ws://a/x", "ws://b/y", "ws://c/z"]);
    connections.rename(0, "y");
    connections.rename(0, "");
    connections.rename(1, "");
    connections.rename(2, "x");
    assert_eq!(names(&connections), ["", "", "x"]);
}

#[test]
fn blank_and_listed_addresses_are_not_added() {
    // verifies REQ_CONN_EDIT
    let mut connections = connections(&["ws://a"]);
    let session = &mut Session::default();
    connections.set_address(Edited::New, "", session);
    connections.set_address(Edited::New, "ws://a", session);
    connections.set_address(Edited::New, "ws://b", session);
    assert_eq!(addresses(&connections), ["ws://a", "ws://b"]);
    connections.set_address(Edited::Connection(0), "ws://b", session);
    connections.set_address(Edited::Connection(0), "ws://c", session);
    assert_eq!(addresses(&connections), ["ws://c", "ws://b"]);
}

#[test]
fn changing_or_removing_a_failed_address_forgets_the_failure() {
    // verifies REQ_LIB_SOURCE_WS
    let mut connections = connections(&["ws://a", "ws://b"]);
    connections
        .failed
        .insert("ws://a".to_owned(), failure("refused", false));
    assert_eq!(
        connections.state("ws://a"),
        State::Failed("refused".to_owned())
    );
    assert_eq!(connections.state("ws://b"), State::Disconnected);
    let mut session = Session::default();
    connections.remove(1, &mut session);
    assert!(!connections.failed.is_empty());
    connections.remove(0, &mut session);
    assert!(connections.failed.is_empty());
    assert!(connections.connections.is_empty());
}

#[test]
fn several_connections_are_opened_at_once() {
    // verifies REQ_CONN_WS
    let mut connections = connections(&["ws://127.0.0.1:1/a", "ws://127.0.0.1:1/b"]);
    let ctx = egui::Context::default();
    let mut session = Session::default();
    connections.apply(Action::Connect(0), &ctx, &mut session);
    connections.apply(Action::Connect(1), &ctx, &mut session);
    connections.apply(Action::Connect(1), &ctx, &mut session);
    assert_eq!(connections.sockets.len(), 2);
    let sources: Vec<&str> = connections
        .sockets
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(sources, ["a", "b"]);
    connections.apply(Action::Disconnect(0), &ctx, &mut session);
    assert_eq!(connections.state("ws://127.0.0.1:1/a"), State::Disconnected);
    assert!(connections.socket("ws://127.0.0.1:1/b").is_some());
}

#[test]
fn an_address_is_added_with_the_plus_button() {
    // verifies REQ_CONN_LIST
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&[]), Session::default()),
    );
    harness.run();
    harness.get_by_label(regular::PLUS).click();
    harness.run();
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .type_text("ws://target/ws");
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().0.connections,
        [Connection {
            name: "ws".to_owned(),
            address: "ws://target/ws".to_owned()
        }]
    );
    assert!(harness.state().0.editing.is_none());
}

#[test]
fn the_connections_cannot_be_changed_while_recording() {
    // verifies REQ_CONN_WS
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (
            connections(&["ws://127.0.0.1:1/a"]),
            Session::recording_from_start(),
        ),
    );
    harness.run();
    harness.get_by_label(regular::PLUS).click();
    harness.get_by_label_contains("ws://127.0.0.1:1/a").click();
    harness.run();
    assert!(harness.state().0.editing.is_none());
    assert!(harness.state().0.sockets.is_empty());

    harness.state_mut().1.recording = false;
    harness.run();
    harness.get_by_label(regular::PLUS).click();
    harness.run();
    assert!(harness.state().0.editing.is_some());
    // starting to record drops the edit
    harness.state_mut().1.recording = true;
    harness.run();
    assert!(harness.state().0.editing.is_none());
    assert_eq!(addresses(&harness.state().0), ["ws://127.0.0.1:1/a"]);
}

#[test]
fn connections_that_broke_while_recording_can_be_connected_again() {
    // verifies REQ_CONN_WS
    let (a, b) = ("ws://127.0.0.1:1/a", "ws://127.0.0.1:1/b");
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&[a, b]), Session::default()),
    );
    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(0), &ctx, session);
    session.recording = true;
    harness.run_steps(2);
    // a breaks: it can be connected again, b was not connected and cannot be
    let (connections, session) = harness.state_mut();
    connections.disconnect(a, session);
    harness.run_steps(2);
    harness.get_by_label_contains(b).click();
    harness.get_by_label_contains(a).click();
    harness.run_steps(2);
    assert!(harness.state().0.state(a).is_active());
    assert!(!harness.state().0.state(b).is_active());
}

#[test]
fn a_connection_that_broke_while_the_list_was_closed_can_be_connected_again() {
    // verifies REQ_CONN_WS
    let (a, b) = ("ws://127.0.0.1:1/a", "ws://127.0.0.1:1/b");
    // the list is shown only once the recording runs
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            if session.recording {
                connections.ui(ui, session);
            }
        },
        (connections(&[a, b]), Session::default()),
    );
    // the recording starts and a breaks before then
    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(0), &ctx, session);
    connections.set_recording(true);
    connections.disconnect(a, session);
    session.recording = true;
    harness.run_steps(2);
    harness.get_by_label_contains(b).click();
    harness.get_by_label_contains(a).click();
    harness.run_steps(2);
    assert!(harness.state().0.state(a).is_active());
    assert!(!harness.state().0.state(b).is_active());
    // the next recording starts with what is connected then
    let (connections, session) = harness.state_mut();
    connections.disconnect(a, session);
    connections.set_recording(false);
    harness.run_steps(2);
    harness.get_by_label_contains(a).click();
    harness.run_steps(2);
    assert!(!harness.state().0.state(a).is_active());
}

#[test]
fn a_connected_row_is_not_highlighted() {
    // verifies REQ_LIB_SOURCE_WS
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::NodeT;

    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&["ws://127.0.0.1:1/a"]), Session::default()),
    );
    harness.run();
    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(0), &ctx, session);
    // the spinner of the connecting row keeps repainting
    harness.run_steps(2);
    assert!(harness.state().0.state("ws://127.0.0.1:1/a").is_active());
    let row = harness.get_by_label_contains("ws://127.0.0.1:1/a");
    assert_ne!(row.accesskit_node().toggled(), Some(Toggled::True));
}

/// A harness showing the list of the connections to `addresses`, run once.
fn listing(addresses: &[&str]) -> Harness<'static, (Connections, Session)> {
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(addresses), Session::default()),
    );
    harness.run();
    harness
}

#[test]
fn a_click_on_a_row_connects_it_and_another_disconnects_it() {
    // verifies REQ_CONN_LIST
    let a = "ws://127.0.0.1:1/a";
    let mut harness = listing(&[a]);
    harness.get_by_label_contains(a).click();
    // the spinner of the connecting row keeps repainting
    harness.run_steps(2);
    assert!(harness.state().0.state(a).is_active());
    harness.get_by_label_contains(a).click();
    harness.run_steps(2);
    assert_eq!(harness.state().0.state(a), State::Disconnected);
}

#[test]
fn the_menu_of_a_row_offers_rename_only_while_disconnected() {
    // verifies REQ_CONN_LIST
    use egui_kittest::kittest::NodeT;

    let a = "ws://127.0.0.1:1/a";
    let mut harness = listing(&[a]);
    for active in [false, true] {
        if active {
            let ctx = harness.ctx.clone();
            let (connections, session) = harness.state_mut();
            connections.apply(Action::Connect(0), &ctx, session);
            harness.run_steps(2);
        }
        harness.get_by_label_contains(a).click_secondary();
        harness.run_steps(2);
        let toggle = if active { "Disconnect" } else { "Connect" };
        // the items, without their icons
        let items: Vec<String> = harness
            .get_all_by_role(egui::accesskit::Role::Button)
            .filter_map(|node| node.accesskit_node().label())
            .filter_map(|label| Some(label.split_once(' ')?.1.to_owned()))
            .collect();
        assert_eq!(
            items,
            [toggle, "Rename", "Edit address", "Delete…"],
            "active {active}"
        );
        let rename = harness.get_by_label_contains("Rename");
        assert_eq!(rename.accesskit_node().is_disabled(), active);
        harness.key_press(egui::Key::Escape);
        harness.run_steps(2);
    }
}

/// Updates `session` and lets `connections` observe it until `count` messages arrived, or
/// 5 s passed. Returns the messages and whether an update started afresh.
fn receive_some(
    connections: &mut Connections,
    session: &mut Session,
    count: usize,
) -> (usize, bool) {
    let (mut messages, mut fresh) = (0, false);
    let start = std::time::Instant::now();
    while messages < count && start.elapsed().as_secs() < 5 {
        let update = session.update(0.0);
        connections.observe(session);
        messages += update.messages;
        fresh |= update.started_fresh;
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    (messages, fresh)
}

fn announce(path: &str) -> Vec<u8> {
    frame(&proto::Message::Actions(vec![action(path, vec![])]))
}

#[test]
fn the_first_connection_to_open_is_passed_on_before_its_messages() {
    // verifies REQ_CONN_WS, REQ_LIB_CONN_SOURCES, REQ_LIB_SOURCE_WS
    let mut connections = connections(&[
        &FakeTarget::serve("127.0.0.1:0/a", FakeTarget::frames(&[announce("x")], false)).url,
        &FakeTarget::serve("127.0.0.1:0/b", FakeTarget::frames(&[announce("y")], false)).url,
    ]);
    let mut session = Session::default();
    let ctx = egui::Context::default();
    connections.apply(Action::Connect(0), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 1), (1, true));
    assert!(session.store.actions.announced("a", "x").is_some());
    connections.apply(Action::Connect(1), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 1), (1, false));
    assert!(session.store.actions.announced("a", "x").is_some());
    assert!(session.store.actions.announced("b", "y").is_some());

    connections.apply(Action::Disconnect(0), &ctx, &mut session);
    connections.apply(Action::Disconnect(1), &ctx, &mut session);
    connections.apply(Action::Connect(1), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 1), (1, true));
    assert!(session.store.actions.announced("a", "x").is_none());
    assert!(session.store.actions.announced("b", "y").is_some());
    assert!(session.take_notices().is_empty());
}

#[test]
fn an_invalid_address_fails_to_connect() {
    // verifies REQ_CONN_ERRORS, REQ_LIB_SOURCE_WS
    let mut connections = connections(&["no address"]);
    let mut session = Session::default();
    connections.apply(Action::Connect(0), &egui::Context::default(), &mut session);
    // natively, the error arrives from the thread connecting
    let start = std::time::Instant::now();
    while !connections.sockets.is_empty() && start.elapsed().as_secs() < 5 {
        session.update(0.0);
        connections.observe(&session);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(matches!(connections.state("no address"), State::Failed(_)));
    let notices = session.take_notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].0, Level::Error);
    assert!(notices[0].1.starts_with("Cannot connect to no address: "));
    assert!(notices[0].1.ends_with(". Is the outpost running?"));
    assert!(session.take_notices().is_empty());
}

/// The frame of the Hellos, a CBOR sequence.
fn hellos_frame(hellos: &[proto::Hello]) -> Vec<u8> {
    hellos
        .iter()
        .flat_map(|hello| frame(&proto::Message::Hello(hello.clone())))
        .collect()
}

#[test]
fn hello_lines_name_the_target_sender_and_clock() {
    // verifies REQ_CONN_HELLO, REQ_CONN_HELLO_SHOW, REQ_CONN_NEWER
    let sonde = proto::Hello {
        sender: Some("sonde 1.2".to_owned()),
        ..hello(1, Some("rig-7"), Some(proto::Clock::Boot))
    };
    let lines = hello_lines(&sonde, "bench");
    assert_eq!(
        lines,
        HelloLines {
            target: Some("rig-7".to_owned()),
            detail: Some("sonde 1.2, time since boot".to_owned()),
            newer: None,
        }
    );

    let epoch = hello(1, Some("bench"), Some(proto::Clock::Epoch));
    let lines = hello_lines(&epoch, "bench");
    assert_eq!(lines.target, None);
    assert_eq!(lines.detail.as_deref(), Some("time of day"));

    let newer = proto::Hello {
        version: 2,
        sender: Some("blip-outpost 0.4".to_owned()),
        ..Default::default()
    };
    let lines = hello_lines(&newer, "bench");
    assert_eq!(lines.detail.as_deref(), Some("blip-outpost 0.4"));
    assert_eq!(
        lines.newer.as_deref(),
        Some("protocol 2 is newer than blip")
    );

    let bare = proto::Hello {
        version: 1,
        ..Default::default()
    };
    assert_eq!(hello_lines(&bare, "bench"), HelloLines::default());
    let empty = proto::Hello {
        name: Some(String::new()),
        ..bare
    };
    assert_eq!(hello_lines(&empty, "bench").target, None);
}

#[test]
fn a_hello_is_kept_and_replaced() {
    // verifies REQ_CONN_HELLO, REQ_CONN_HELLO_SHOW
    let sonde = |name| proto::Hello {
        sender: Some("sonde 1.2".to_owned()),
        ..hello(1, Some(name), Some(proto::Clock::Boot))
    };
    let frame = hellos_frame(&[sonde("one"), sonde("two")]);
    let address = FakeTarget::serve("127.0.0.1:0/a", FakeTarget::frames(&[frame], false)).url;
    let mut harness = harness_builder(egui::vec2(300.0, 200.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            session.update(0.0);
            connections.observe(session);
            connections.ui(ui, session);
        },
        (connections(&[&address]), Session::default()),
    );
    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(0), &ctx, session);
    let start = std::time::Instant::now();
    while !harness.state().0.greeted(&address) && start.elapsed().as_secs() < 5 {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // both Hellos arrive in one frame
    while harness.state().0.hellos[&address].name.as_deref() != Some("two")
        && start.elapsed().as_secs() < 5
    {
        harness.step();
    }
    harness.run_steps(2);
    assert_eq!(
        harness.state().0.hellos[&address].name.as_deref(),
        Some("two")
    );
    harness.get_by_label_contains("sonde 1.2, time since boot");

    let (connections, session) = harness.state_mut();
    connections.apply(Action::Disconnect(0), &ctx, session);
    harness.run_steps(2);
    assert!(harness.state().0.hellos.contains_key(&address));
    assert!(!harness.state().0.greeted(&address));
    harness.get_by_label_contains("sonde 1.2, time since boot");

    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(0), &ctx, session);
    let start = std::time::Instant::now();
    while !harness.state().0.greeted(&address) && start.elapsed().as_secs() < 5 {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(harness.state().0.greeted(&address));
}

#[test]
fn a_newer_protocol_is_warned_once_per_connect() {
    // verifies REQ_CONN_NEWER
    let sample = frame(&proto::Message::Samples(block(
        "x",
        vec![proto::Data::Uint(1)],
        proto::SampleTimes::Period {
            timestamp: 0,
            period: 1,
        },
    )));
    let v2 = hello(2, None, None);
    let mut frame = hellos_frame(std::slice::from_ref(&v2));
    frame.extend(&sample);
    let mut twice = hellos_frame(&[v2.clone(), v2]);
    twice.extend(&sample);
    let mut old = hellos_frame(&[hello(1, None, None)]);
    old.extend(&sample);
    let ctx = egui::Context::default();
    let mut session = Session::default();

    let mut connections = connections(&[
        &FakeTarget::serve("127.0.0.1:0/a", FakeTarget::frames(&[frame], false)).url,
        &FakeTarget::serve("127.0.0.1:0/b", FakeTarget::frames(&[twice], false)).url,
        &FakeTarget::serve("127.0.0.1:0/c", FakeTarget::frames(&[old], false)).url,
    ]);
    connections.apply(Action::Connect(0), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 2).0, 2);
    let warning = "a sends protocol 2, blip reads up to 1. Update blip to see all of it.";
    assert_eq!(connections.take_warnings(), [warning]);
    let address = connections.connections[0].address.clone();
    assert_eq!(connections.state(&address), State::Newer(2));
    assert_eq!(connections.newer(), ["a: protocol 2 is newer than blip"]);

    connections.apply(Action::Connect(1), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 3).0, 3);
    assert_eq!(connections.take_warnings().len(), 1);

    connections.apply(Action::Disconnect(0), &ctx, &mut session);
    connections.apply(Action::Connect(0), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 2).0, 2);
    assert_eq!(connections.take_warnings(), [warning]);

    connections.apply(Action::Connect(2), &ctx, &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 2).0, 2);
    assert!(connections.take_warnings().is_empty());
    let address = connections.connections[2].address.clone();
    assert_eq!(connections.state(&address), State::Connected);
    assert_eq!(connections.newer().len(), 2);
}

/// A client that is sent `sent` and has each invocation it sends answered with an
/// accepted result.
fn answering(
    sent: Vec<u8>,
) -> impl Fn(&mut tungstenite::WebSocket<std::net::TcpStream>) + Send + Sync + 'static {
    move |socket| {
        socket
            .send(tungstenite::Message::Binary(sent.clone().into()))
            .unwrap();
        while let Ok(message) = socket.read() {
            let tungstenite::Message::Binary(bytes) = message else {
                continue;
            };
            let Ok(proto::Request::Invoke(invocation)) = serde_cbor_2::from_slice(&bytes) else {
                continue;
            };
            let result = proto::Message::ActionResult(proto::ActionResult {
                id: invocation.id,
                result: Ok(()),
            });
            socket
                .send(tungstenite::Message::Binary(frame(&result).into()))
                .unwrap();
        }
    }
}

/// Updates `session` and lets `connections` observe it until `done`, or 5 s passed.
fn update_until(
    connections: &mut Connections,
    session: &mut Session,
    done: impl Fn(&Connections, &Session) -> bool,
) {
    let start = std::time::Instant::now();
    while !done(connections, session) && start.elapsed().as_secs() < 5 {
        session.update(0.0);
        connections.observe(session);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn connections_are_sources_of_the_session() {
    // verifies REQ_LIB_CONN_SOURCES, REQ_LIB_SOURCE_SAME_NAME, REQ_LIB_SOURCE_WS
    use crate::store::actions::{ActionId, Outcome};

    let mut messages = vec![
        proto::Message::Hello(hello(1, Some("rig-7"), Some(proto::Clock::Boot))),
        proto::Message::Actions(vec![action("reset", vec![])]),
        sample(1_000, "rpm", proto::Data::Float(1.0)),
        record(2_000, "log/rig", proto::level::WARN, "hot"),
    ];
    let sent: Vec<u8> = messages
        .drain(..)
        .flat_map(|message| frame(&message))
        .collect();
    let address = FakeTarget::serve("127.0.0.1:0/rig", answering(sent.clone())).url;
    let mut frame_b = hellos_frame(&[hello(1, Some("two"), None)]);
    frame_b.extend(frame(&sample(1_000, "y", 1.0)));
    let b = FakeTarget::serve("127.0.0.1:0/b", FakeTarget::frames(&[frame_b], false)).url;
    let c = "ws://127.0.0.1:1/c".to_owned();
    let mut connections = connections(&[&address, &b, &c]);
    // all three without a name, so the session tells them apart by their ids only
    for index in 0..3 {
        connections.rename(index, "");
    }
    let unnamed = HashSet::from([String::new()]);
    let mut session = Session::recording_from_start();
    let ctx = egui::Context::default();
    connections.apply(Action::Connect(0), &ctx, &mut session);

    // the connections poll nothing: only the session does
    for _ in 0..5 {
        connections.observe(&session);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(session.store.all_traces().count(), 0);
    assert_eq!(session.recorder.messages(), 0);
    assert!(!connections.is_connected());

    assert_eq!(receive_some(&mut connections, &mut session, 4).0, 4);
    assert!(session.store.all_traces().any(|trace| trace.path == "rpm"));
    assert_eq!(session.store.logs(None).entries().count(), 1);
    assert!(session.store.actions.announced("", "reset").is_some());
    assert_eq!(session.open_sources(), unnamed);
    assert_eq!(connections.hellos[&address].name.as_deref(), Some("rig-7"));
    assert!(connections.greeted(&address));

    // the same frame through an inbox makes the same recording
    let mut other = Session::recording_from_start();
    let mut inbox = other.inbox("", 0.0);
    inbox.opened();
    inbox.frame(&sent);
    assert_eq!(other.recorder.to_file(), session.recorder.to_file());

    let action = ActionId::new("", "reset");
    session.invoker.invoke(&action, None, vec![], 0.0);
    session.send_invocations();
    update_until(&mut connections, &mut session, |_, session| {
        session.invoker.outcome(&action, 0.0) != Some(&Outcome::Pending)
    });
    assert!(matches!(
        session.invoker.outcome(&action, 0.0),
        Some(Outcome::Accepted(_))
    ));
    assert!(session.take_notices().is_empty());

    connections.apply(Action::Connect(1), &ctx, &mut session);
    update_until(&mut connections, &mut session, |connections, session| {
        connections.greeted(&b) && session.store.all_traces().count() == 2
    });
    assert_eq!(connections.hellos[&address].name.as_deref(), Some("rig-7"));
    assert_eq!(connections.hellos[&b].name.as_deref(), Some("two"));
    let paths: Vec<&str> = session.store.all_traces().map(|trace| trace.path).collect();
    assert!(paths.contains(&"rpm") && paths.contains(&"y"), "{paths:?}");
    assert_eq!(session.open_sources(), unnamed);

    connections.apply(Action::Connect(2), &ctx, &mut session);
    update_until(&mut connections, &mut session, |connections, _| {
        matches!(connections.state(&c), State::Failed(_))
    });
    let notices = session.take_notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].0, Level::Error);
    assert!(
        notices[0]
            .1
            .starts_with("Cannot connect to ws://127.0.0.1:1/c: "),
        "{notices:?}"
    );
    assert_eq!(connections.state(&address), State::Connected);
    assert_eq!(connections.state(&b), State::Connected);

    connections.apply(Action::Disconnect(0), &ctx, &mut session);
    assert_eq!(connections.state(&address), State::Disconnected);
    assert_eq!(connections.state(&b), State::Connected);
    assert!(connections.is_connected());
    assert_eq!(session.open_sources(), unnamed);
    assert!(session.take_notices().is_empty());
}

/// Receives until no connection is open or being opened, or 5 s passed.
fn receive_until_idle(connections: &mut Connections, session: &mut Session) {
    let start = std::time::Instant::now();
    while !connections.is_idle() && start.elapsed().as_secs() < 5 {
        session.update(0.0);
        connections.observe(session);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn a_connection_closed_by_the_other_side_is_lost() {
    // verifies REQ_CONN_ERRORS, REQ_CONN_STATUS, REQ_LIB_SOURCE_WS
    let address = FakeTarget::serve("127.0.0.1:0/a", FakeTarget::frames(&[vec![1]], true)).url;
    let mut connections = connections(&[&address]);
    let mut session = Session::default();
    connections.apply(Action::Connect(0), &egui::Context::default(), &mut session);
    assert_eq!(receive_some(&mut connections, &mut session, 1), (1, true));
    receive_until_idle(&mut connections, &mut session);
    assert_eq!(
        connections.state(&address),
        State::Lost(CLOSED_REASON.to_owned())
    );
    assert_eq!(connections.status(), Status::Failed { lost: true });
    assert_eq!(
        session.take_notices(),
        [(Level::Error, format!("{address} closed the connection"))]
    );
}

#[test]
fn the_status_sums_up_the_connections() {
    // verifies REQ_CONN_STATUS, REQ_LIB_CONN_STATUS
    let (a, b) = ("ws://127.0.0.1:1/a", "ws://127.0.0.1:1/b");
    let ctx = egui::Context::default();
    let mut session = Session::default();
    let mut connections = connections(&[a, b]);
    assert_eq!(connections.status(), Status::None);
    connections
        .failed
        .insert(a.to_owned(), failure("refused", false));
    assert_eq!(connections.status(), Status::Failed { lost: false });
    connections
        .failed
        .insert(b.to_owned(), failure("broke", true));
    assert_eq!(connections.status(), Status::Failed { lost: true });
    connections.remove(1, &mut session);
    assert_eq!(connections.status(), Status::Failed { lost: false });
    // being opened beats failed
    connections.set_address(Edited::New, b, &mut session);
    connections.apply(Action::Connect(1), &ctx, &mut session);
    assert_eq!(connections.status(), Status::Connecting);

    // open beats being opened, another failed one is a problem
    let served = FakeTarget::serve("127.0.0.1:0/c", FakeTarget::frames(&[vec![]], false)).url;
    connections.set_address(Edited::New, &served, &mut session);
    connections.apply(Action::Connect(2), &ctx, &mut session);
    update_until(&mut connections, &mut session, |connections, _| {
        connections.is_connected()
    });
    assert_eq!(connections.status(), Status::Open { problem: true });
    connections.remove(0, &mut session);
    connections.remove(0, &mut session);
    assert_eq!(connections.status(), Status::Open { problem: false });
}

#[test]
fn a_preset_keeps_the_open_connections_it_also_has() {
    // verifies REQ_PRESETS
    let (a, b, c) = (
        "ws://127.0.0.1:1/a",
        "ws://127.0.0.1:1/b",
        "ws://127.0.0.1:1/c",
    );
    let ctx = egui::Context::default();
    let mut session = Session::default();
    let mut connections = connections(&[a, b, c]);
    connections.apply(Action::Connect(0), &ctx, &mut session);
    connections.apply(Action::Connect(1), &ctx, &mut session);
    connections
        .failed
        .insert(c.to_owned(), failure("refused", false));
    let connection = |name: &str, address: &str| Connection {
        name: name.to_owned(),
        address: address.to_owned(),
    };
    // b is renamed, so its messages would change their source: it is disconnected
    connections.set_saved(
        vec![
            connection("x", "ws://x"),
            connection("a", a),
            connection("renamed", b),
        ],
        &mut session,
    );
    let sockets: Vec<&str> = (connections.sockets.iter())
        .map(|socket| socket.address.as_str())
        .collect();
    assert_eq!(sockets, [a]);
    assert!(connections.state(a).is_active());
    assert_eq!(connections.state(b), State::Disconnected);
    assert!(connections.failed.is_empty());
}

#[test]
fn an_address_without_a_scheme_gets_ws() {
    // verifies REQ_CONN_EDIT
    assert_eq!(with_scheme("target:3000/ws"), "ws://target:3000/ws");
    assert_eq!(with_scheme("wss://target/ws"), "wss://target/ws");
    let ctx = egui::Context::default();
    let mut session = Session::default();
    let mut connections = connections(&[]);
    let edit = Action::StartEdit(Edited::New, Field::Address);
    connections.apply(edit, &ctx, &mut session);
    connections.editing.as_mut().unwrap().text = " target:3000/ws ".to_owned();
    connections.apply(Action::FinishEdit { entered: true }, &ctx, &mut session);
    assert_eq!(addresses(&connections), ["ws://target:3000/ws"]);
    assert!(connections.editing.is_none());
}

/// Starts editing `field` of `edited` with `text` and finishes it, with Enter if
/// `entered`. Returns why it is refused, if it is.
fn finish(
    connections: &mut Connections,
    edited: Edited,
    field: Field,
    text: &str,
    entered: bool,
) -> Option<&'static str> {
    let ctx = egui::Context::default();
    let mut session = Session::default();
    connections.apply(Action::StartEdit(edited, field), &ctx, &mut session);
    connections.editing.as_mut().unwrap().text = text.to_owned();
    connections.apply(Action::FinishEdit { entered }, &ctx, &mut session);
    let editing = connections.editing.take()?;
    assert!(editing.refused);
    let (note, error) = connections.edit_note(&editing).unwrap();
    assert!(error);
    Some(note)
}

#[test]
fn a_refused_edit_stays_open_and_tells_why() {
    // verifies REQ_CONN_EDIT
    let mut connections = connections(&["ws://a/x", "ws://b/y"]);
    let (new, first) = (Edited::New, Edited::Connection(0));
    let address = Field::Address;
    let taken = Some("Another connection has this address");
    let blank = Some("Enter the address to connect to");
    assert_eq!(finish(&mut connections, new, address, "a/x", true), taken);
    assert_eq!(
        finish(&mut connections, first, address, "ws://b/y", false),
        taken
    );
    assert_eq!(finish(&mut connections, first, address, " ", false), blank);
    assert_eq!(finish(&mut connections, new, address, "", true), blank);
    assert_eq!(
        finish(&mut connections, first, Field::Name, "y", true),
        Some("Another connection has this name")
    );
    // a new address left blank by a click elsewhere is dropped, a value kept is fine
    assert_eq!(finish(&mut connections, new, address, "", false), None);
    assert_eq!(
        finish(&mut connections, first, address, "ws://a/x", true),
        None
    );
    assert_eq!(
        finish(&mut connections, first, Field::Name, "x", true),
        None
    );
    assert_eq!(addresses(&connections), ["ws://a/x", "ws://b/y"]);
}

#[test]
fn a_refused_address_is_shown_in_the_list() {
    // verifies REQ_CONN_EDIT
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&["ws://a"]), Session::default()),
    );
    harness.run();
    harness.get_by_label(regular::PLUS).click();
    harness.run();
    // a blank field tells why only once finishing it is refused
    assert!(
        harness
            .query_by_label("Enter the address to connect to")
            .is_none()
    );
    harness
        .get_by_role(egui::accesskit::Role::TextInput)
        .type_text("a");
    harness.run();
    harness.get_by_label("Another connection has this address");
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(harness.state().0.editing.is_some());
    assert_eq!(addresses(&harness.state().0), ["ws://a"]);
}

#[test]
fn a_click_that_ends_an_edit_also_does_what_it_is_for() {
    // verifies REQ_CONN_LIST, REQ_CONN_EDIT
    let mut harness = listing(&["ws://a", "ws://b"]);
    let edit = |harness: &mut Harness<'_, (Connections, Session)>, text: &str| {
        let ctx = harness.ctx.clone();
        let (connections, session) = harness.state_mut();
        let edit = Action::StartEdit(Edited::Connection(1), Field::Address);
        connections.apply(edit, &ctx, session);
        connections.editing.as_mut().unwrap().text = text.to_owned();
        harness.run();
    };
    edit(&mut harness, "ws://c");
    harness.get_by_label(regular::PLUS).click();
    harness.run();
    assert_eq!(addresses(&harness.state().0), ["ws://a", "ws://c"]);
    let editing = harness.state().0.editing.as_ref().unwrap();
    assert!(editing.edited == Edited::New && editing.text.is_empty());

    // but a refused edit stays open and tells why
    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::CancelEdit, &ctx, session);
    edit(&mut harness, "ws://a");
    for item in ["Rename", "Edit address", "Delete…", regular::PLUS] {
        if item != regular::PLUS {
            harness
                .get_by_role_and_label(egui::accesskit::Role::Button, "a\nws://a")
                .click_secondary();
            harness.run();
        }
        harness.get_by_label_contains(item).click();
        harness.run();
        let connections = &harness.state().0;
        let editing = connections.editing.as_ref().expect(item);
        assert_eq!(editing.edited, Edited::Connection(1), "{item}");
        assert_eq!(editing.text, "ws://a", "{item}");
        assert_eq!(connections.deleting, None, "{item}");
        harness.get_by_label("Another connection has this address");
    }
}

#[test]
fn editing_the_address_of_a_connection_tells_it_disconnects() {
    // verifies REQ_CONN_EDIT
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&["ws://127.0.0.1:1/a"]), Session::default()),
    );
    let ctx = harness.ctx.clone();
    let edit = Action::StartEdit(Edited::Connection(0), Field::Address);
    let (connections, session) = harness.state_mut();
    connections.apply(edit, &ctx, session);
    harness.run();
    let note = "A new address disconnects this connection";
    assert!(harness.query_by_label(note).is_none());
    let (connections, session) = harness.state_mut();
    connections.apply(Action::CancelEdit, &ctx, session);
    connections.apply(Action::Connect(0), &ctx, session);
    let edit = Action::StartEdit(Edited::Connection(0), Field::Address);
    connections.apply(edit, &ctx, session);
    harness.run_steps(2);
    harness.get_by_label(note);
}

#[test]
fn deleting_a_connection_is_confirmed() {
    // verifies REQ_CONN_EDIT
    let (a, b) = ("ws://127.0.0.1:1/a", "ws://127.0.0.1:1/b");
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (connections, session): &mut (Connections, Session)| {
            connections.ui(ui, session);
        },
        (connections(&[a, b]), Session::default()),
    );
    harness.run();
    harness.get_by_label_contains(a).click_secondary();
    harness.run();
    harness.get_by_label_contains("Delete…").click();
    harness.run();
    harness.get_by_label("Delete a?");
    assert!(harness.state().0.is_editing());
    // Escape keeps it
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Delete a?").is_none());
    assert_eq!(addresses(&harness.state().0), [a, b]);

    let ctx = harness.ctx.clone();
    let (connections, session) = harness.state_mut();
    connections.apply(Action::AskRemove(0), &ctx, session);
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(addresses(&harness.state().0), [a, b]);

    // a connected one is disconnected too, Enter confirms
    let (connections, session) = harness.state_mut();
    connections.apply(Action::Connect(1), &ctx, session);
    connections.apply(Action::AskRemove(1), &ctx, session);
    harness.run_steps(2);
    harness.get_by_label("Disconnect and delete b?");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(addresses(&harness.state().0), [a]);
    assert!(harness.state().0.is_idle());

    let (connections, session) = harness.state_mut();
    connections.apply(Action::AskRemove(0), &ctx, session);
    harness.run();
    harness.get_by_label("Delete").click();
    harness.run();
    assert!(addresses(&harness.state().0).is_empty());
    assert!(!harness.state().0.is_editing());
}

#[test]
fn clearing_the_failures_leaves_no_status() {
    // verifies REQ_CONN_STATUS, REQ_LIB_CONN_STATUS
    let address = "ws://127.0.0.1:1/a";
    let mut connections = connections(&[address]);
    (connections.failed).insert(address.to_owned(), failure("broke", true));
    assert_eq!(connections.status(), Status::Failed { lost: true });
    connections.disconnect_all(&mut Session::default());
    assert_eq!(connections.status(), Status::Failed { lost: true });
    connections.clear_failures();
    assert_eq!(connections.status(), Status::None);
}
