use super::*;
use crate::store::MemoryStore;
use crate::store::actions::DRAG_INTERVAL;
use crate::store::testing::{action, sample};
use crate::widgets::testing::{ViewState, click, harness_builder, view_ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn param(kind: ParamKind) -> Param {
    Param {
        name: "p".to_owned(),
        kind,
        unit: String::new(),
        default: None,
    }
}

#[test]
fn values_fit_the_kind_and_bounds_of_parameters() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let int = param(ParamKind::Int {
        min: Some(-5),
        max: Some(5),
    });
    assert_eq!(fit(&int, &Data::Float(2.6)), Some(Data::Uint(3)));
    assert_eq!(fit(&int, &Data::Int(-9)), Some(Data::Int(-5)));
    assert_eq!(fit(&int, &Data::from("x")), None);
    let choice = param(choice(&["a", "b"]));
    assert_eq!(fit(&choice, &Data::from("b")), Some(Data::from("b")));
    assert_eq!(fit(&choice, &Data::from("c")), None);
    assert_eq!(fit(&param(ParamKind::Bool), &Data::Uint(1)), None);
}

#[test]
fn integers_fit_exactly_and_bounds_the_wrong_way_round_do_not_panic() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let unbounded = param(register());
    let big = Data::Uint((1 << 53) + 1);
    assert_eq!(fit(&unbounded, &big), Some(big.clone()));
    assert_eq!(
        fit(&unbounded, &Data::Uint(u64::MAX)),
        Some(Data::Uint(u64::MAX))
    );
    let reversed = param(ParamKind::Int {
        min: Some(5),
        max: Some(1),
    });
    assert!(fit(&reversed, &Data::Uint(3)).is_some());
    let reversed = param(ParamKind::Float {
        min: Some(5.0),
        max: Some(1.0),
        step: None,
    });
    assert!(fit(&reversed, &Data::Float(3.0)).is_some());
}

#[test]
fn inputs_start_from_the_readback_the_default_or_the_lowest_value() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut speed = param(ParamKind::Int {
        min: Some(100),
        max: Some(3000),
    });
    assert_eq!(initial(&speed, None), Data::Uint(100));
    speed.default = Some(Data::Uint(1500));
    assert_eq!(initial(&speed, None), Data::Uint(1500));
    assert_eq!(initial(&speed, Some(Data::Float(1432.4))), Data::Uint(1432));
    // a readback that does not fit is ignored
    assert_eq!(initial(&speed, Some(Data::from("fast"))), Data::Uint(1500));
    let level = param(choice(&["info", "warn"]));
    assert_eq!(initial(&level, None), Data::from("info"));
    let ratio = param(ParamKind::Float {
        min: Some(-1.0),
        max: None,
        step: None,
    });
    assert_eq!(initial(&ratio, None), Data::Float(0.0));
}

#[test]
fn steps_show_their_decimals() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    assert_eq!(decimals(1.0), 0);
    assert_eq!(decimals(0.5), 1);
    assert_eq!(decimals(0.25), 2);
}

type State = ViewState<Actions>;

fn named(name: &str, kind: ParamKind) -> Param {
    Param {
        name: name.to_owned(),
        ..param(kind)
    }
}

/// An integer parameter without bounds.
fn register() -> ParamKind {
    ParamKind::Int {
        min: None,
        max: None,
    }
}

/// A number parameter without bounds.
fn ratio() -> ParamKind {
    ParamKind::Float {
        min: None,
        max: None,
        step: None,
    }
}

/// An integer parameter from 0 to 100, shown as a slider.
fn percent() -> ParamKind {
    ParamKind::Int {
        min: Some(0),
        max: Some(100),
    }
}

/// A parameter choosing one of `options`.
fn choice(options: &[&str]) -> ParamKind {
    ParamKind::Enum(options.iter().map(|option| option.to_string()).collect())
}

/// A harness showing a view of `actions`, announced by the connection without a
/// name.
fn harness(actions: Vec<ActionDescriptor>) -> Harness<'static, State> {
    stepped_harness(actions, 1.0 / 4.0)
}

/// A harness like [`harness`] whose frames are `step_dt` seconds apart.
fn stepped_harness(actions: Vec<ActionDescriptor>, step_dt: f32) -> Harness<'static, State> {
    let view = Actions {
        shown: actions.iter().map(|action| action.path.clone()).collect(),
        ..Actions::default()
    };
    let mut state = ViewState::new(view, MemoryStore::default());
    state.model.actions.set("", actions);
    state.invoker.connected.insert(String::new());
    state.invoker.recording = true;
    let mut harness = harness_builder(egui::vec2(800.0, 600.0))
        .with_step_dt(step_dt)
        .build_ui_state(|ui, state: &mut State| view_ui(ui, state, false), state);
    harness.run();
    harness
}

/// The paths and arguments of the invocations sent since the last call.
fn sent(harness: &mut egui_kittest::Harness<'_, State>) -> Vec<(String, Data)> {
    harness
        .state_mut()
        .invoker
        .take_outbox()
        .into_iter()
        .map(|(_, proto::Request::Invoke(invocation))| (invocation.path, invocation.args))
        .collect()
}

/// The connections and paths of the invocations sent since the last call.
fn sent_to(harness: &mut egui_kittest::Harness<'_, State>) -> Vec<(String, String)> {
    harness
        .state_mut()
        .invoker
        .take_outbox()
        .into_iter()
        .map(|(source, proto::Request::Invoke(invocation))| (source, invocation.path))
        .collect()
}

#[test]
fn buttons_and_toggles_send_right_away() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![
        action("reset", vec![]),
        action("enable", vec![named("on", ParamKind::Bool)]),
    ]);
    click(&mut harness, &format!("{PLAY} Run"));
    assert_eq!(
        sent(&mut harness),
        [("reset".to_owned(), Data::Record(vec![]))]
    );
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert_eq!(
        sent(&mut harness),
        [(
            "enable".to_owned(),
            Data::Record(vec![("on".to_owned(), Data::Bool(true))])
        )]
    );
}

#[test]
fn several_parameters_are_sent_with_the_send_button() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_SENDING, REQ_CTRL_VIEW
    let mut harness = harness(vec![action(
        "move",
        vec![
            named("mode", choice(&["slow", "fast"])),
            named("far", ParamKind::Bool),
        ],
    )]);
    harness.get_by_label("fast").click();
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert!(sent(&mut harness).is_empty());
    click(&mut harness, &format!("{PAPER_PLANE_RIGHT} Send"));
    let args = Data::Record(vec![
        ("mode".to_owned(), Data::from("fast")),
        ("far".to_owned(), Data::Bool(true)),
    ]);
    assert_eq!(sent(&mut harness), [("move".to_owned(), args)]);
}

#[test]
fn several_parameters_chosen_to_be_sent_on_change_are_sent_at_most_every_interval() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_SENDING, REQ_CTRL_VIEW
    let mut harness = stepped_harness(
        vec![action(
            "move",
            vec![
                named("mode", choice(&["slow", "fast"])),
                named("far", ParamKind::Bool),
            ],
        )],
        0.01,
    );
    harness.state_mut().view.on_change.insert("move".to_owned());
    harness.run();
    assert!(
        harness
            .query_by_label(&format!("{PAPER_PLANE_RIGHT} Send"))
            .is_none()
    );
    let args = |mode: &str, far: bool| {
        Data::Record(vec![
            ("mode".to_owned(), Data::from(mode)),
            ("far".to_owned(), Data::Bool(far)),
        ])
    };

    click(&mut harness, "fast");
    assert_eq!(
        sent(&mut harness),
        [("move".to_owned(), args("fast", false))]
    );
    // a change right after is held back until the interval has passed
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert!(sent(&mut harness).is_empty());
    let now = harness.ctx.input(|input| input.time);
    harness.state_mut().invoker.update(now + DRAG_INTERVAL);
    assert_eq!(
        sent(&mut harness),
        [("move".to_owned(), args("fast", true))]
    );
}

#[test]
fn confirmed_actions_keep_their_send_button() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let confirmed = ActionDescriptor {
        confirm: true,
        ..action(
            "move",
            vec![
                named("far", ParamKind::Bool),
                named("slow", ParamKind::Bool),
            ],
        )
    };
    assert!(!can_send_on_change(&confirmed));
    let mut harness = harness(vec![confirmed]);
    harness.state_mut().view.on_change.insert("move".to_owned());
    harness.run();
    harness.get_by_label(&format!("{PAPER_PLANE_RIGHT} Send…"));
}

fn reboot() -> ActionDescriptor {
    ActionDescriptor {
        confirm: true,
        description: "Restarts the device".to_owned(),
        ..action("reboot", vec![])
    }
}

#[test]
fn confirmed_actions_are_selected_then_carried_out_in_their_row() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_CONFIRM, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![reboot()]);
    click(&mut harness, &format!("{PLAY} Run…"));
    assert!(sent(&mut harness).is_empty());
    // the description says what it does
    harness.get_by_label("Restarts the device");
    click(&mut harness, "Run reboot");
    assert_eq!(sent(&mut harness).len(), 1);
    assert!(harness.query_by_label("Run reboot").is_none());
    assert!(harness.query_by_label("Restarts the device").is_none());
}

#[test]
fn selected_actions_are_cancelled_or_lapse() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_CONFIRM, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![reboot()]);
    let run = format!("{PLAY} Run…");
    click(&mut harness, &run);
    click(&mut harness, "Cancel");
    assert!(harness.query_by_label("Run reboot").is_none());

    click(&mut harness, &run);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(harness.query_by_label("Run reboot").is_none());

    click(&mut harness, &run);
    // frames of a quarter of a second
    harness.run_steps((ARM_SECONDS * 4.0) as usize - 4);
    harness.get_by_label("Run reboot");
    harness.run_steps(5);
    assert!(harness.query_by_label("Run reboot").is_none());
    assert!(sent(&mut harness).is_empty());
}

#[test]
fn selected_actions_lapse_once_disabled() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_CONFIRM, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![reboot()]);
    click(&mut harness, &format!("{PLAY} Run…"));
    // the target disables the action while it is selected
    let disabled = ActionDescriptor {
        enabled: false,
        ..reboot()
    };
    harness.state_mut().model.actions.set("", vec![disabled]);
    harness.run_steps(2);
    assert!(harness.query_by_label("Run reboot").is_none());
    // and enables it again: it is not selected any more
    harness.state_mut().model.actions.set("", vec![reboot()]);
    harness.run_steps(2);
    assert!(harness.query_by_label("Run reboot").is_none());
    assert!(sent(&mut harness).is_empty());
}

#[test]
fn confirmed_forms_send_their_values_and_lapse_when_changed() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_CONFIRM, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let move_to = ActionDescriptor {
        confirm: true,
        ..action("move", vec![named("far", ParamKind::Bool)])
    };
    let mut harness = harness(vec![move_to]);
    click(&mut harness, &format!("{PAPER_PLANE_RIGHT} Send…"));
    harness.get_by_label("Send move");
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert!(harness.query_by_label("Send move").is_none());
    click(&mut harness, &format!("{PAPER_PLANE_RIGHT} Send…"));
    click(&mut harness, "Send move");
    let args = Data::Record(vec![("far".to_owned(), Data::Bool(true))]);
    assert_eq!(sent(&mut harness), [("move".to_owned(), args)]);
}

#[test]
fn the_reason_of_a_disabled_action_shows_below_it_while_connected() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let calibrating = ActionDescriptor {
        enabled: false,
        disabled_reason: Some("calibrating".to_owned()),
        ..action("calibrate", vec![])
    };
    let mut harness = harness(vec![calibrating.clone()]);
    harness.get_by_label("calibrating");
    // not while disconnected, when all actions are disabled
    harness.state_mut().invoker.connected.clear();
    harness.run_steps(2);
    assert!(harness.query_by_label("calibrating").is_none());
    // nor once enabled again, if the outpost leaves the reason
    harness.state_mut().invoker.connected.insert(String::new());
    let enabled = ActionDescriptor {
        enabled: true,
        ..calibrating
    };
    harness.state_mut().model.actions.set("", vec![enabled]);
    harness.run_steps(2);
    assert!(harness.query_by_label("calibrating").is_none());
}

#[test]
fn actions_are_carried_out_only_while_recording() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action("reset", vec![])]);
    let run = format!("{PLAY} Run");
    assert!(harness.query_by_label(START_RECORDING).is_none());
    harness.state_mut().invoker.recording = false;
    harness.run_steps(2);
    harness.get_by_label(START_RECORDING);
    assert!(harness.get_by_label(&run).accesskit_node().is_disabled());
    click(&mut harness, &run);
    assert!(sent(&mut harness).is_empty());
    // while disconnected that is the reason, not recording
    harness.state_mut().invoker.connected.clear();
    harness.run_steps(2);
    assert!(harness.query_by_label(START_RECORDING).is_none());
    harness.state_mut().invoker.connected.insert(String::new());
    harness.state_mut().invoker.recording = true;
    harness.run_steps(2);
    click(&mut harness, &run);
    assert_eq!(sent(&mut harness).len(), 1);
}

#[test]
fn buttons_are_disabled_while_disconnected_or_disabled() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let disabled = ActionDescriptor {
        enabled: false,
        ..action("off", vec![])
    };
    let mut harness = harness(vec![action("reset", vec![]), disabled]);
    let run = format!("{PLAY} Run");
    // the number of disabled and of enabled buttons
    let buttons = |harness: &egui_kittest::Harness<'_, State>| {
        let count = |disabled: bool| {
            harness
                .query_all_by(|node| {
                    node.label().as_deref() == Some(run.as_str()) && node.is_disabled() == disabled
                })
                .count()
        };
        (count(true), count(false))
    };
    harness.state_mut().invoker.connected.clear();
    harness.run_steps(2);
    assert_eq!(buttons(&harness), (2, 0));
    harness.state_mut().invoker.connected.insert(String::new());
    harness.run_steps(2);
    assert_eq!(buttons(&harness), (1, 1));
}

#[test]
fn chosen_actions_show_also_when_not_announced() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_MISSING, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action("a", vec![]), action("b", vec![])]);
    harness.state_mut().view.shown = ["b".to_owned(), "gone".to_owned()].into();
    harness.run_steps(2);
    assert!(harness.query_by_label("a").is_none());
    harness.get_by_label("b");
    harness.get_by_label("Not announced by any outpost");
    // an action the chosen outpost does not announce
    harness.state_mut().view.outpost = Some("robby".to_owned());
    harness.run_steps(2);
    assert_eq!(
        harness.get_all_by_label("Not announced by robby").count(),
        2
    );
}

#[test]
fn only_the_actions_checked_in_the_tree_show() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action("a", vec![])]);
    harness.state_mut().view.shown = BTreeSet::new();
    harness.run_steps(2);
    harness.get_by_label("Check the actions to show in the tree on the left");
}

#[test]
fn new_views_show_no_actions_until_checked() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    use crate::widgets::view::{View, ViewType};

    let mut view = View::new(ViewType::Actions, "actions".to_owned());
    let shown = view.selection_mut().unwrap().paths;
    assert!(shown.is_empty());
    shown.insert("a".to_owned());
    match &view.kind {
        super::super::ViewKind::Actions(actions) => {
            assert_eq!(actions.shown, ["a".to_owned()].into());
        }
        _ => unreachable!(),
    }
}

/// A harness whose view shows "reset", which the `outposts` announce, with the
/// `connected` ones open.
fn announced_by(outposts: &[&str], connected: &[&str]) -> egui_kittest::Harness<'static, State> {
    let mut harness = harness(vec![]);
    let state = harness.state_mut();
    for outpost in outposts {
        state
            .model
            .actions
            .set(outpost, vec![action("reset", vec![])]);
    }
    state.view.shown = ["reset".to_owned()].into();
    state.invoker.connected = connected
        .iter()
        .map(|outpost| outpost.to_string())
        .collect();
    harness.run_steps(2);
    harness
}

#[test]
fn actions_are_sent_to_the_chosen_outpost() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = announced_by(&["a", "b"], &["a", "b"]);
    let run = format!("{PLAY} Run");
    // by default to the first outpost announcing it
    click(&mut harness, &run);
    assert_eq!(
        sent_to(&mut harness),
        [("a".to_owned(), "reset".to_owned())]
    );

    harness.state_mut().view.outpost = Some("b".to_owned());
    harness.run_steps(2);
    click(&mut harness, &run);
    assert_eq!(
        sent_to(&mut harness),
        [("b".to_owned(), "reset".to_owned())]
    );

    // disabled while the chosen outpost is not connected, also if another is
    harness.state_mut().invoker.connected.remove("b");
    harness.run_steps(2);
    assert!(harness.get_by_label(&run).accesskit_node().is_disabled());
}

#[test]
fn by_default_actions_are_sent_to_an_open_connection() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    // the outpost connected before, whose actions are still known, and the one now
    let mut harness = announced_by(&["old", "new"], &["new"]);
    let run = format!("{PLAY} Run");
    click(&mut harness, &run);
    assert_eq!(
        sent_to(&mut harness),
        [("new".to_owned(), "reset".to_owned())]
    );
    // with none open, the first announcing it shows, disabled
    harness.state_mut().invoker.connected.clear();
    harness.run_steps(2);
    assert!(harness.get_by_label(&run).accesskit_node().is_disabled());
}

#[test]
fn the_announced_readback_shows_and_starts_the_inputs_unless_off() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let enable = ActionDescriptor {
        readback: Some("on".to_owned()),
        ..action("enable", vec![named("on", ParamKind::Bool)])
    };
    let mut harness = harness(vec![enable]);
    receive(&mut harness, "on", 0, Data::Bool(true));
    let checked = |harness: &egui_kittest::Harness<'_, State>| {
        let checkbox = harness.get_by_role(egui::accesskit::Role::CheckBox);
        checkbox.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
    };
    harness.run_steps(2);
    assert!(checked(&harness));
    // the checkbox shows the readback, the text only while they differ
    assert!(harness.query_by_label_contains("reads").is_none());
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert!(!checked(&harness));
    harness.get_by_label("Reads on");

    // the readback turned off
    harness.state_mut().invoker.inputs.clear();
    harness
        .state_mut()
        .view
        .readbacks_off
        .insert("enable".to_owned());
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("reads").is_none());
    assert!(!checked(&harness));
}

/// A harness showing the properties of an actions view showing "speed", which the
/// connections "a" and "b" announce, "a" with the readback "rpm", with no
/// connection open.
fn properties_harness() -> egui_kittest::Harness<'static, (Actions, MemoryStore)> {
    let mut model = MemoryStore::default();
    let speed = |readback: Option<&str>| ActionDescriptor {
        readback: readback.map(str::to_owned),
        ..action("speed", vec![])
    };
    model.actions.set("a", vec![speed(Some("rpm"))]);
    model.actions.set("b", vec![speed(None)]);
    let view = Actions {
        shown: ["speed".to_owned()].into(),
        ..Actions::default()
    };
    let mut harness = harness_builder(egui::vec2(300.0, 600.0)).build_ui_state(
        |ui, (view, model): &mut (Actions, MemoryStore)| {
            let connected = HashSet::new();
            let context = PropertiesContext {
                store: model,
                connected: &connected,
                plots: &super::super::NO_PLOTS,
            };
            view.properties_ui(ui, &context);
        },
        (view, model),
    );
    harness.run();
    harness
}

/// Opens the dropdown showing `selected` and clicks its option `option`.
fn choose(
    harness: &mut egui_kittest::Harness<'_, (Actions, MemoryStore)>,
    selected: &str,
    option: &str,
) {
    harness
        .get_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some(selected)
        })
        .click();
    harness.run();
    harness
        .get_all_by_label(option)
        .last()
        .expect("the option is listed")
        .click();
    harness.run();
}

/// The checkbox of the readback in the properties of `harness`.
fn readback_checkbox<'a>(
    harness: &'a egui_kittest::Harness<'_, (Actions, MemoryStore)>,
) -> egui_kittest::Node<'a> {
    harness.get_by_role(egui::accesskit::Role::CheckBox)
}

#[test]
fn the_outpost_of_the_actions_is_chosen_among_those_announcing_actions() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = properties_harness();
    choose(&mut harness, "First announcing", "b");
    assert_eq!(harness.state().0.outpost.as_deref(), Some("b"));
    // the readback follows the outpost, which announces none
    let checkbox = readback_checkbox(&harness);
    assert!(checkbox.accesskit_node().is_disabled());
    assert_eq!(
        checkbox.accesskit_node().label().as_deref(),
        Some("none announced")
    );

    // a chosen outpost that is gone is still listed
    harness.state_mut().0.outpost = Some("gone".to_owned());
    harness.run();
    choose(&mut harness, "gone", "First announcing");
    assert_eq!(harness.state().0.outpost, None);
}

#[test]
fn the_announced_readback_is_turned_off_and_on() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = properties_harness();
    let toggled = |harness: &egui_kittest::Harness<'_, (Actions, MemoryStore)>| {
        readback_checkbox(harness).accesskit_node().toggled()
            == Some(egui::accesskit::Toggled::True)
    };
    assert!(toggled(&harness));
    readback_checkbox(&harness).click();
    harness.run();
    assert_eq!(harness.state().0.readbacks_off, ["speed".to_owned()].into());
    assert!(!toggled(&harness));
    readback_checkbox(&harness).click();
    harness.run();
    assert!(harness.state().0.readbacks_off.is_empty());
}

#[test]
fn actions_with_several_parameters_are_switched_to_be_sent_on_change() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_SENDING, REQ_CTRL_VIEW
    let mut harness = properties_harness();
    assert!(harness.query_by_label("On change").is_none());
    let point = action(
        "speed",
        vec![named("x", ParamKind::Bool), named("y", ParamKind::Bool)],
    );
    harness.state_mut().1.actions.set("a", vec![point]);
    harness.run();
    harness.get_by_label("On change").click();
    harness.run();
    assert_eq!(harness.state().0.on_change, ["speed".to_owned()].into());
    harness.get_by_label("Send button").click();
    harness.run();
    assert!(harness.state().0.on_change.is_empty());
}

/// A number parameter from 0 to 1.
fn gain() -> ParamKind {
    ParamKind::Float {
        min: Some(0.0),
        max: Some(1.0),
        step: None,
    }
}

#[test]
fn number_inputs_list_bounded_numbers_as_sliders_until_field_is_chosen() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_NUMBER, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = properties_harness();
    assert!(harness.query_by_label("Number inputs").is_none());
    let half = |min, max| ParamKind::Int { min, max };
    let speed = action(
        "speed",
        vec![
            named("level", percent()),
            named("gain", gain()),
            named("low", half(Some(0), None)),
            named("high", half(None, Some(9))),
            named("offset", ratio()),
        ],
    );
    harness.state_mut().1.actions.set("a", vec![speed]);
    harness.run();
    harness.get_by_label("Number inputs");
    for (label, listed) in [
        ("speed level", true),
        ("speed gain", true),
        ("speed low", false),
        ("speed high", false),
        ("speed offset", false),
    ] {
        assert_eq!(harness.query_by_label(label).is_some(), listed, "{label}");
    }
    let chosen = |harness: &egui_kittest::Harness<'_, (Actions, MemoryStore)>, option| {
        (harness.get_all_by_label(option))
            .map(|button| button.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
            .collect::<Vec<_>>()
    };
    assert_eq!(chosen(&harness, "Slider"), [true, true]);
    harness
        .get_all_by_label("Field")
        .next()
        .expect("a Field")
        .click();
    harness.run();
    assert_eq!(harness.state().0.fields, ["speed:level".to_owned()].into());
    assert_eq!(chosen(&harness, "Field"), [true, false]);
}

#[test]
fn a_number_field_keeps_its_number_within_the_bounds() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_NUMBER, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    use egui::accesskit::Role;
    for (kind, role, typed, kept) in [
        (percent(), Role::TextInput, "250", Data::Uint(100)),
        (percent(), Role::TextInput, "-3", Data::Uint(0)),
        (gain(), Role::SpinButton, "5", Data::Float(1.0)),
        (gain(), Role::SpinButton, "-2", Data::Float(0.0)),
    ] {
        let mut harness = harness(vec![action("level", vec![named("p", kind)])]);
        harness.state_mut().view.fields.insert("level:p".to_owned());
        harness.run();
        assert!(harness.query_by_role(Role::Slider).is_none());
        harness.get_by_role(role).click();
        harness.run_steps(2);
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.get_by_role(role).type_text(typed);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(2);
        let key = (ActionId::new("", "level"), "p".to_owned());
        assert_eq!(harness.state().invoker.inputs[&key], kept, "{typed}");
    }
}

#[test]
fn layouts_of_older_versions_load() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let all: Actions = serde_json::from_str(r#"{"shown": null, "fields": []}"#).unwrap();
    assert!(all.shown.is_empty() && all.outpost.is_none());
    let chosen: Actions = serde_json::from_str(
        r#"{"shown": ["a"], "outposts": {"a": "robby"}, "readbacks": {"a": null}}"#,
    )
    .unwrap();
    assert_eq!(chosen.shown, ["a".to_owned()].into());
    assert!(chosen.outpost.is_none() && chosen.readbacks_off.is_empty());

    let view = Actions {
        outpost: Some("robby".to_owned()),
        readbacks_off: ["a".to_owned()].into(),
        ..Actions::default()
    };
    let json = serde_json::to_string(&view).unwrap();
    let loaded: Actions = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.outpost, view.outpost);
    assert_eq!(loaded.readbacks_off, view.readbacks_off);
}

#[test]
fn clicking_a_slider_sends_its_new_value_once() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action("level", vec![named("p", percent())])]);
    harness.get_by_role(egui::accesskit::Role::Slider).click();
    harness.run_steps(3);
    let sent = sent(&mut harness);
    assert_eq!(sent.len(), 1);
    assert_ne!(
        sent[0].1,
        Data::Record(vec![("p".to_owned(), Data::Uint(0))])
    );
}

/// Receives the value at `path` from the connection without a name, while not
/// recording.
fn receive(
    harness: &mut egui_kittest::Harness<'_, State>,
    path: &str,
    timestamp: u64,
    value: Data,
) {
    let message = sample(timestamp, path, value);
    crate::store::testing::receive_unrecorded(&mut harness.state_mut().model, "", &message);
}

/// Types `text` into the only text field and enters it.
fn enter_text(harness: &mut egui_kittest::Harness<'_, State>, text: &str) {
    let field = || egui::accesskit::Role::TextInput;
    harness.get_by_role(field()).focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.get_by_role(field()).type_text(text);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
}

/// Answers the invocation `id` sent to the connection without a name.
fn answer(harness: &mut egui_kittest::Harness<'_, State>, id: u32, result: Result<(), &str>) {
    let result = proto::ActionResult {
        id,
        result: result.map_err(str::to_owned),
    };
    let state = harness.state_mut();
    state.invoker.receive("", &result, 0.0, &state.model);
    harness.run_steps(2);
}

fn field_text(harness: &egui_kittest::Harness<'_, State>) -> String {
    let field = harness.get_by_role(egui::accesskit::Role::TextInput);
    field.value().unwrap_or_default()
}

#[test]
fn rejected_values_go_back() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let read_back = ActionDescriptor {
        readback: Some("rb".to_owned()),
        ..action("poke", vec![named("v", register())])
    };
    let mut ratio = named("r", register());
    ratio.default = Some(Data::Uint(3));
    let form = action(
        "message",
        vec![
            named("level", choice(&["info", "warn"])),
            named("text", ParamKind::String),
        ],
    );
    // the action, what is done until it is rejected, the invocations sent, what the field
    // shows then and the reason shown
    type Until = fn(&mut Harness<'static, State>);
    let rows: [(_, Until, _, _, _); 5] = [
        // to the accepted one
        (
            action("poke", vec![named("v", register())]),
            |h| {
                enter_text(h, "5");
                answer(h, 0, Ok(()));
                enter_text(h, "7");
            },
            2,
            "5",
            "7 rejected: no",
        ),
        // to what showed before and not to the readback, e.g. a speed still settling
        (
            read_back,
            |h| {
                receive(h, "rb", 0, Data::Uint(10));
                h.run_steps(2);
                // the input starts from the readback
                h.state_mut().invoker.inputs.clear();
                h.run_steps(2);
                assert_eq!(field_text(h), "10");
                enter_text(h, "50");
                receive(h, "rb", 1, Data::Uint(4));
                h.run_steps(2);
            },
            1,
            "10",
            "50 rejected: no",
        ),
        // text is kept to correct it
        (
            action("say", vec![named("text", ParamKind::String)]),
            |h| enter_text(h, "helo"),
            1,
            "helo",
            "helo rejected: no",
        ),
        // without an accepted one to the default
        (
            action("ratio", vec![ratio]),
            |h| enter_text(h, "9"),
            1,
            "3",
            "9 rejected: no",
        ),
        // forms keep their inputs
        (
            form,
            |h| {
                enter_text(h, "pump stalled");
                h.get_by_label("warn").click();
                click(h, &format!("{PAPER_PLANE_RIGHT} Send"));
            },
            1,
            "pump stalled",
            "Rejected: no",
        ),
    ];
    for (descriptor, until, invocations, field, reason) in rows {
        let mut harness = harness(vec![descriptor]);
        until(&mut harness);
        assert_eq!(sent(&mut harness).len(), invocations, "{reason}");
        answer(&mut harness, invocations as u32 - 1, Err("no"));
        assert_eq!(field_text(&harness), field, "{reason}");
        harness.get_by_label(reason);
        // the reason stays until the next invocation
        enter_text(&mut harness, "6");
        let next = !sent(&mut harness).is_empty();
        assert_eq!(harness.query_by_label(reason).is_none(), next, "{reason}");
    }
}

#[test]
fn a_dragged_slider_goes_back_only_once_let_go() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action("level", vec![named("p", percent())])]);
    let input = |harness: &egui_kittest::Harness<'_, State>| {
        let key = (ActionId::new("", "level"), "p".to_owned());
        harness.state().invoker.inputs[&key].clone()
    };
    let rect = harness.get_by_role(egui::accesskit::Role::Slider).rect();
    let press = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    harness.event(egui::Event::PointerMoved(rect.left_center()));
    harness.event(press(rect.left_center(), true));
    harness.run_steps(1);
    harness.event(egui::Event::PointerMoved(rect.center()));
    harness.run_steps(2);
    let dragged = input(&harness);
    assert_ne!(dragged, Data::Uint(0));
    assert_eq!(sent(&mut harness).len(), 1);
    // rejected while still held: the slider stays and says nothing yet
    answer(&mut harness, 0, Err("too high"));
    assert_eq!(input(&harness), dragged);
    assert!(harness.query_by_label_contains("rejected").is_none());
    harness.event(press(rect.center(), false));
    harness.run_steps(3);
    assert_eq!(input(&harness), Data::Uint(0));
    assert!(sent(&mut harness).is_empty());
    harness.get_by_label_contains("rejected: too high");
}

#[test]
fn an_array_readback_is_written_in_the_shape_of_its_trace() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW, REQ_LIB_STORE
    // verifies REQ_LIB_STORE_ONLY
    use crate::store::testing::{receive, receive_unrecorded};
    let mut model = MemoryStore::default();
    let set = ActionDescriptor {
        readback: Some("m".to_owned()),
        ..action("set", vec![])
    };
    model.actions.set("", vec![set]);
    let row = |a, b| Data::Array(vec![Data::Uint(a), Data::Uint(b)]);
    let message = sample(0, "m", Data::Array(vec![row(1, 2), row(3, 40)]));
    // a line per row also while the trace is not kept
    for receive in [receive_unrecorded, receive] {
        receive(&mut model, "", &message);
        assert_eq!(
            latest_text(&model, "m").as_deref(),
            Some("[[1,  2],\n [3, 40]]")
        );
    }
}

#[test]
fn changed_inputs_of_a_form_are_marked_until_sent() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![action(
        "message",
        vec![
            named("level", choice(&["info", "warn"])),
            named("far", ParamKind::Bool),
        ],
    )]);
    assert!(harness.query_by_label("Changed").is_none());
    click(&mut harness, "warn");
    assert_eq!(harness.query_all_by_label("Changed").count(), 1);
    harness.get_by_role(egui::accesskit::Role::CheckBox).click();
    harness.run_steps(2);
    assert_eq!(harness.query_all_by_label("Changed").count(), 2);
    click(&mut harness, &format!("{PAPER_PLANE_RIGHT} Send"));
    assert_eq!(sent(&mut harness).len(), 1);
    assert!(harness.query_by_label("Changed").is_none());
    // changing back to what was sent is no change
    click(&mut harness, "info");
    click(&mut harness, "warn");
    assert!(harness.query_by_label("Changed").is_none());
}

#[test]
fn forms_sent_on_change_and_inputs_sent_at_once_are_not_marked() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    let mut harness = harness(vec![
        action("enable", vec![named("on", ParamKind::Bool)]),
        action(
            "move",
            vec![
                named("mode", choice(&["slow", "fast"])),
                named("far", ParamKind::Bool),
            ],
        ),
    ]);
    harness.state_mut().view.on_change.insert("move".to_owned());
    harness.run();
    click(&mut harness, "fast");
    harness
        .get_all_by_role(egui::accesskit::Role::CheckBox)
        .next()
        .unwrap()
        .click();
    harness.run_steps(2);
    assert!(harness.query_by_label("Changed").is_none());
}

#[test]
fn typed_values_are_sent_on_enter() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_PENDING, REQ_CTRL_SAFE, REQ_CTRL_TYPED
    // verifies REQ_CTRL_VIEW
    use egui::accesskit::Role::{Label, SpinButton, TextInput};
    let marked = |harness: &Harness<'_, State>, shown: bool, text: &str| {
        for label in ["Enter to send", "Changed"] {
            assert_eq!(
                harness.query_by_label(label).is_some(),
                shown,
                "{text}: {label}"
            );
        }
    };
    let type_in = |harness: &mut Harness<'_, State>, role, text: &str| {
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.get_by_role(role).type_text(text);
        harness.run_steps(2);
    };
    let enter = |harness: &mut Harness<'_, State>| {
        harness.key_press(egui::Key::Enter);
        harness.run_steps(2);
    };
    let click_field = |harness: &mut Harness<'_, State>, role| {
        harness.get_by_role(role).click();
        harness.run_steps(2);
    };
    let args = |value| Data::Record(vec![("v".to_owned(), value)]);
    // the kind, its field, a text and the value it sends, and for a number a draft and
    // its value
    let rows = [
        (
            ParamKind::String,
            TextInput,
            ("hello", Data::from("hello")),
            None,
        ),
        // integers exactly
        (
            register(),
            TextInput,
            ("9007199254740993", Data::Uint((1 << 53) + 1)),
            Some(("12", Data::Uint(12))),
        ),
        (
            ratio(),
            SpinButton,
            ("125", Data::Float(125.0)),
            Some(("12", Data::Float(12.0))),
        ),
    ];
    for (kind, role, (text, value), draft) in rows {
        let mut harness = harness(vec![action("poke", vec![named("v", kind)])]);
        click_field(&mut harness, role);
        // focusing alone changes nothing
        marked(&harness, false, text);
        type_in(&mut harness, role, text);
        // neither clicking the field nor typing sends
        assert!(sent(&mut harness).is_empty(), "{text}");
        // a text field is marked while typed in, a spin button once left
        if role == TextInput {
            marked(&harness, true, text);
        }
        enter(&mut harness);
        assert_eq!(sent(&mut harness), [("poke".to_owned(), args(value))]);
        marked(&harness, false, text);
        let Some((draft, drafted)) = draft else {
            continue;
        };
        // clicking elsewhere, here its name, leaves the field without sending; the name
        // names the field, so it is found by its text
        click_field(&mut harness, role);
        type_in(&mut harness, role, draft);
        harness
            .get_by(|node| node.role() == Label && node.value().as_deref() == Some("poke"))
            .click();
        harness.run_steps(2);
        assert!(!harness.get_by_role(role).is_focused(), "{text}");
        assert!(sent(&mut harness).is_empty(), "{text}");
        marked(&harness, true, draft);
        harness.run_steps(4);
        assert!(sent(&mut harness).is_empty(), "{text}");
        // Enter in the field sends the draft
        click_field(&mut harness, role);
        enter(&mut harness);
        assert_eq!(sent(&mut harness), [("poke".to_owned(), args(drafted))]);
        marked(&harness, false, text);
        // Enter without a draft sends nothing again
        click_field(&mut harness, role);
        enter(&mut harness);
        assert!(sent(&mut harness).is_empty(), "{text}");
        // text that is no number is dropped
        click_field(&mut harness, role);
        type_in(&mut harness, role, "x");
        enter(&mut harness);
        assert!(sent(&mut harness).is_empty(), "{text}");
    }

    // in a form with a Send button the parameter gets the dot
    let mut harness = harness(vec![action(
        "form",
        vec![named("v", register()), named("on", ParamKind::Bool)],
    )]);
    click_field(&mut harness, TextInput);
    type_in(&mut harness, TextInput, "7");
    harness.get_by_label("Changed");
    assert!(sent(&mut harness).is_empty());
}

#[test]
fn pending_invocations() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_PENDING, REQ_CTRL_SAFE, REQ_CTRL_TYPED
    // verifies REQ_CTRL_VIEW
    let mut harness = harness(vec![action("reset", vec![])]);
    let run = format!("{PLAY} Run");
    let disabled =
        |harness: &Harness<'_, State>| harness.get_by_label(&run).accesskit_node().is_disabled();
    // a double click runs it once; frames are a quarter of a second
    for _ in 0..2 {
        harness.get_by_label(&run).click();
        harness.run_steps(1);
    }
    assert_eq!(sent(&mut harness).len(), 1);
    // the seconds are counted after the first
    assert!(harness.query_by_label("1 s").is_none());
    harness.run_steps(2);
    harness.get_by_label("1 s");
    assert!(disabled(&harness));
    click(&mut harness, &run);
    assert!(sent(&mut harness).is_empty());
    // once answered it runs again
    answer(&mut harness, 0, Ok(()));
    assert!(!disabled(&harness));
    click(&mut harness, &run);
    assert_eq!(sent(&mut harness).len(), 1);
    // unanswered for six seconds it says how long it waits
    for _ in 0..24 {
        let now = harness.ctx.input(|input| input.time);
        harness.state_mut().invoker.update(now);
        harness.run_steps(1);
    }
    harness.get_by_label_contains("s, a late answer still counts");
    // a late answer still counts
    answer(&mut harness, 1, Err("busy"));
    harness.get_by_label("Rejected: busy");
}

#[test]
fn the_handle_of_a_slider_is_opaque_in_both_themes() {
    // verifies REQ_CTRL_ACTION, REQ_CTRL_FEEDBACK, REQ_CTRL_SAFE, REQ_CTRL_VIEW
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.set_theme(theme);
        let mut visuals = ctx.style_of(theme).visuals.clone();
        opaque_handle(&mut visuals);
        let w = &visuals.widgets;
        for state in [w.inactive, w.hovered, w.active] {
            assert_eq!(state.bg_fill.a(), 255, "{theme:?}");
        }
    }
}
