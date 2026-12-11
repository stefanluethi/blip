use super::*;
use crate::store::logs::DEFAULT_PATH;
use crate::store::testing::{hello, receive, record};
use crate::widgets::testing::harness_builder;
use crate::widgets::time::TimeBase;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// A table showing the logs without a path.
fn table() -> LogTable {
    LogTable {
        paths: BTreeSet::from([DEFAULT_PATH.to_owned()]),
        ..LogTable::default()
    }
}

fn create_entry(level: LogLevel, message: &str) -> LogEntry {
    LogEntry {
        time: 0,
        level,
        message: message.to_string(),
    }
}

/// An entry at `time` with the level and the message given.
fn at(time: u64, level: LogLevel, message: &str) -> LogEntry {
    LogEntry {
        time,
        ..create_entry(level, message)
    }
}

/// The paths and the indices of the shown entries.
fn shown(table: &LogTable) -> Vec<(&str, u32)> {
    let paths = &table.shown_for.as_ref().unwrap().paths;
    (table.shown.iter())
        .map(|shown| (&*paths[shown.path as usize].path, shown.index))
        .collect()
}

/// The indices of the shown entries of the logs without a path.
fn shown_indices(table: &LogTable) -> Vec<u32> {
    shown(table).into_iter().map(|(_, index)| index).collect()
}

/// A harness showing `logs` in `table`.
fn logs_harness(
    mut table: LogTable,
    logs: Logs,
    mut time: TimeRange,
    size: egui::Vec2,
) -> Harness<'static> {
    harness_builder(size).build_ui(move |ui| table.ui(ui, &logs, &mut time))
}

#[test]
fn new_entries_are_filtered_and_all_again_when_the_filter_or_order_changes() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    logs.push("", at(1, LogLevel::Info, "message"));
    logs.push("", at(2, LogLevel::Warn, "message"));
    let mut table = table();
    table.filter.hidden_levels.insert(LogLevel::Info);
    table.update_shown(&logs);
    assert_eq!(shown_indices(&table), [1]);

    logs.push("", at(3, LogLevel::Warn, "message"));
    logs.push("", at(4, LogLevel::Info, "message"));
    table.update_shown(&logs);
    assert_eq!(shown_indices(&table), [1, 2]);

    table.filter.hidden_levels.clear();
    table.update_shown(&logs);
    assert_eq!(shown_indices(&table), [0, 1, 2, 3]);

    // an entry before the others moves them on
    table.filter.hidden_levels.insert(LogLevel::Info);
    table.update_shown(&logs);
    logs.push("", at(0, LogLevel::Warn, "message"));
    table.update_shown(&logs);
    assert_eq!(shown_indices(&table), [0, 2, 3]);
}

/// Records at "motor" and at "robot/arm".
fn logs_of_two_paths() -> Logs {
    let mut logs = Logs::default();
    for path in ["motor", "robot/arm"] {
        logs.push(path, create_entry(LogLevel::Info, "message"));
    }
    logs
}

#[test]
fn entries_gone_from_the_store_leave_the_table() {
    // verifies REQ_MEM_CONSISTENT, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut store = crate::store::MemoryStore::default();
    for time in 1..=5 {
        let message = record(time, "", 2, &format!("message {time}"));
        receive(&mut store, "a", &message);
    }
    let mut table = table();
    table.update_shown(&store.logs);
    assert_eq!(shown_indices(&table), [0, 1, 2, 3, 4]);
    // keeps the entries at the newest time only
    store.set_memory_limit(1);
    table.update_shown(&store.logs);
    assert_eq!(shown_indices(&table), [0]);
    assert_eq!(
        store.logs.get(DEFAULT_PATH).unwrap().entries[0].message,
        "message 5"
    );
}

#[test]
fn only_the_logs_of_the_picked_paths_are_shown() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let logs = logs_of_two_paths();
    let mut table = LogTable {
        paths: BTreeSet::from(["motor".to_owned()]),
        ..LogTable::default()
    };
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("motor", 0)]);
    table.paths.insert("robot/arm".to_owned());
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("motor", 0), ("robot/arm", 0)]);
    // a path no longer picked is no longer shown
    table.paths.remove("motor");
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("robot/arm", 0)]);
}

#[test]
fn the_entries_of_several_paths_are_shown_in_the_order_of_their_times() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    logs.push("motor", at(1, LogLevel::Info, "message"));
    logs.push("robot", at(2, LogLevel::Info, "message"));
    logs.push("motor", at(3, LogLevel::Info, "message"));
    let mut table = LogTable {
        paths: BTreeSet::from(["motor".to_owned(), "robot".to_owned()]),
        ..LogTable::default()
    };
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("motor", 0), ("robot", 0), ("motor", 1)]);
    // appended to its path, but before an entry of the other one
    logs.push("robot", at(2, LogLevel::Info, "message"));
    logs.push("motor", at(4, LogLevel::Info, "message"));
    table.update_shown(&logs);
    let expected = [
        ("motor", 0),
        ("robot", 0),
        ("robot", 1),
        ("motor", 1),
        ("motor", 2),
    ];
    assert_eq!(shown(&table), expected);
    // a path whose first entry arrives, after the known ones of the same time
    table.paths.insert("arm".to_owned());
    logs.push("arm", at(3, LogLevel::Info, "message"));
    table.update_shown(&logs);
    assert_eq!(shown(&table)[3..5], [("motor", 1), ("arm", 0)]);
    // an entry before the others of its path, which alone is filtered again
    logs.push("robot", at(0, LogLevel::Info, "message"));
    table.update_shown(&logs);
    let expected = [
        ("robot", 0),
        ("motor", 0),
        ("robot", 1),
        ("robot", 2),
        ("motor", 1),
        ("arm", 0),
        ("motor", 2),
    ];
    assert_eq!(shown(&table), expected);
}

fn paths_of(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

#[test]
fn paths_are_written_relative_to_the_folder_they_share() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let folder = |paths: &[&str]| common_folder_len(paths.iter().copied());
    assert_eq!(folder(&["log/default", "log/imu", "log/motor/left"]), 4);
    assert_eq!(folder(&["log/imu"]), 4);
    assert_eq!(folder(&["log/a", "log/a/b"]), 4);
    assert_eq!(folder(&["log/a/x", "log/a/y"]), 6);
    assert_eq!(folder(&["log/imu", "motor"]), 0);
    assert_eq!(folder(&["logger/x", "log/y"]), 0);
    assert_eq!(folder(&["motor"]), 0);
    assert_eq!(folder(&[]), 0);
    // multibyte, no panic
    assert_eq!(folder(&["møtor/a", "møtor/b"]), 7);
}

#[test]
fn the_path_is_always_shown_relative_to_the_folder() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let harness = |paths: &[&str]| {
        let mut logs = Logs::default();
        for path in ["log/default", "log/imu", "log/motor/left", "motor"] {
            logs.push(path, at(1, LogLevel::Info, "message"));
        }
        let table = LogTable {
            paths: paths_of(paths),
            ..LogTable::default()
        };
        logs_harness(table, logs, TimeRange::default(), egui::vec2(600.0, 300.0))
    };
    let header = format!("Path {}", regular::CARET_DOWN);
    let several = harness(&["log/default", "log/imu", "log/motor/left"]);
    several.get_by_label(&header);
    several.get_by_label("default");
    several.get_by_label("imu");
    several.get_by_label("motor/left");
    let single = harness(&["log/imu"]);
    single.get_by_label(&header);
    single.get_by_label("imu");
    let mixed = harness(&["log/imu", "motor"]);
    mixed.get_by_label("log/imu");
    mixed.get_by_label("motor");
}

#[test]
fn hidden_paths_hide_all_their_entries() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    logs.push("log/default", at(1, LogLevel::Info, "a"));
    logs.push("log/imu", at(2, LogLevel::Warn, "b"));
    logs.push("log/imu", at(3, LogLevel::Info, "c"));
    let mut table = LogTable {
        paths: paths_of(&["log/default", "log/imu"]),
        ..LogTable::default()
    };
    table.filter.hidden_paths.insert("log/imu".to_owned());
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("log/default", 0)]);
    table.filter.hidden_paths.clear();
    table.update_shown(&logs);
    assert_eq!(
        shown(&table),
        [("log/default", 0), ("log/imu", 0), ("log/imu", 1)]
    );
}

/// A harness showing `logs` in `table`, which it keeps to look at its filters.
fn filters_harness(table: LogTable, logs: Logs) -> Harness<'static, (LogTable, Logs)> {
    let mut time = TimeRange::default();
    harness_builder(egui::vec2(600.0, 300.0)).build_ui_state(
        move |ui, (table, logs): &mut (LogTable, Logs)| table.ui(ui, logs, &mut time),
        (table, logs),
    )
}

#[test]
fn the_path_filter_checks_paths_and_all_or_none() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    logs.push("log/default", at(1, LogLevel::Info, "a"));
    logs.push("log/imu", at(2, LogLevel::Warn, "b"));
    logs.push("log/imu", at(3, LogLevel::Info, "c"));
    logs.push("log/motor/left", at(4, LogLevel::Info, "d"));
    let table = LogTable {
        paths: paths_of(&["log/default", "log/imu", "log/motor/left"]),
        ..LogTable::default()
    };
    let mut harness = filters_harness(table, logs);
    harness
        .get_by_label(&format!("Path {}", regular::CARET_DOWN))
        .click();
    harness.run_steps(4);
    harness
        .get_by_role_and_label(egui::accesskit::Role::CheckBox, "imu")
        .click();
    harness.run_steps(4);
    assert_eq!(
        harness.state().0.filter.hidden_paths,
        paths_of(&["log/imu"])
    );
    harness.get_by_label(&format!("Path {}", regular::FUNNEL));
    harness.get_by_label("None").click();
    harness.run_steps(4);
    assert_eq!(
        harness.state().0.filter.hidden_paths,
        paths_of(&["log/default", "log/imu", "log/motor/left"])
    );
    harness.get_by_label("All").click();
    harness.run_steps(4);
    assert!(harness.state().0.filter.hidden_paths.is_empty());
}

#[test]
fn hidden_paths_are_saved_and_new_paths_show() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_SAVED, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut table = LogTable {
        paths: paths_of(&["log/default", "log/imu"]),
        ..LogTable::default()
    };
    table.filter.hidden_paths.insert("log/imu".to_owned());
    let json = serde_json::to_string(&table).unwrap();
    let mut table: LogTable = serde_json::from_str(&json).unwrap();
    assert_eq!(table.filter.hidden_paths, paths_of(&["log/imu"]));
    let mut logs = Logs::default();
    logs.push("log/default", at(1, LogLevel::Info, "a"));
    logs.push("log/imu", at(2, LogLevel::Info, "b"));
    table.paths.insert("log/gps".to_owned());
    logs.push("log/gps", at(3, LogLevel::Info, "c"));
    table.update_shown(&logs);
    assert_eq!(shown(&table), [("log/default", 0), ("log/gps", 0)]);
}

#[test]
fn levels_search_and_match_case_are_saved_and_show_the_same_records() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_SAVED, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    for (time, level, message) in [
        (1, LogLevel::Info, "Motor on"),
        (2, LogLevel::Info, "motor off"),
        (3, LogLevel::Debug, "Motor speed"),
        (4, LogLevel::Warn, "Motor hot"),
    ] {
        logs.push("", at(time, level, message));
    }
    let mut table = table();
    table.filter.hidden_levels.insert(LogLevel::Debug);
    table.filter.message_regex = "Motor".to_owned();
    table.filter.case_sensitive = true;
    table.update_shown(&logs);
    assert_eq!(shown_indices(&table), [0, 3]);
    let json = serde_json::to_string(&table).unwrap();
    let mut loaded: LogTable = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.filter, table.filter);
    loaded.update_shown(&logs);
    assert_eq!(shown_indices(&loaded), [0, 3]);
}

#[test]
fn autoscroll_button_stays_visible_in_a_small_view() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    for _ in 0..100 {
        logs.push("", create_entry(LogLevel::Info, "message"));
    }
    let size = egui::vec2(400.0, 120.0);
    let harness = logs_harness(table(), logs, TimeRange::default(), size);
    let button = harness.get_by_label(regular::ARROW_LINE_DOWN);
    assert!(button.rect().bottom() <= size.y);
}

#[test]
fn autoscroll_keeps_up_with_new_entries() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    let mut table = table();
    let mut time = TimeRange::default();
    let newest = std::rc::Rc::new(std::cell::Cell::new(0));
    let shared = newest.clone();
    let mut frame = 0;
    let mut harness = harness_builder(egui::vec2(600.0, 200.0)).build_ui(move |ui| {
        // the harness turns the animations off, which hid the lag
        ui.ctx().all_styles_mut(|style| {
            style.scroll_animation = egui::style::ScrollAnimation::default();
        });
        frame += 1;
        if frame % 7 == 0 {
            let message = format!("message {}", frame / 7);
            logs.push("", create_entry(LogLevel::Info, &message));
            shared.set(frame / 7);
        }
        table.ui(ui, &logs, &mut time);
    });
    for step in 0..300 {
        harness.input_mut().time = Some(f64::from(step) / 60.0);
        harness.step();
    }
    let footer = harness.get_by_label(regular::ARROW_LINE_DOWN).rect();
    let newest = format!("message {}", newest.get());
    let entry = harness.get_by_label(&newest).rect();
    assert!(entry.bottom() <= footer.top());
}

#[test]
fn the_header_holds_the_filters() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_LEVEL_FILTER, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut harness = logs_harness(
        table(),
        Logs::default(),
        TimeRange::default(),
        egui::vec2(600.0, 300.0),
    );
    harness
        .get_by_label(&format!("Level {}", regular::CARET_DOWN))
        .click();
    harness.run();
    harness.get_by_label("ERROR");
    harness.get_by_label("TRACE");
}

#[test]
fn the_level_filter_checks_all_or_none_and_shows_the_funnel() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_LEVEL_FILTER, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut harness = filters_harness(table(), Logs::default());
    let header = |icon: &str| format!("Level {icon}");
    harness.get_by_label(&header(regular::CARET_DOWN)).click();
    harness.run_steps(4);
    harness
        .get_by_role_and_label(egui::accesskit::Role::CheckBox, "DEBUG")
        .click();
    harness.run_steps(4);
    let hidden =
        |harness: &Harness<'_, (LogTable, Logs)>| harness.state().0.filter.hidden_levels.clone();
    assert_eq!(hidden(&harness), BTreeSet::from([LogLevel::Debug]));
    harness.get_by_label(&header(regular::FUNNEL));
    harness.get_by_label("None").click();
    harness.run_steps(4);
    assert_eq!(hidden(&harness), BTreeSet::from(LogLevel::ALL));
    harness.get_by_label(&header(regular::FUNNEL));
    harness.get_by_label("All").click();
    harness.run_steps(4);
    assert!(hidden(&harness).is_empty());
    harness.get_by_label(&header(regular::CARET_DOWN));
}

#[test]
fn hidden_levels_are_filtered() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_LEVEL_FILTER, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut table = table();
    let debug_entry = create_entry(LogLevel::Debug, "debug message");
    let warn_entry = create_entry(LogLevel::Warn, "warn message");

    assert!(table.matches(&debug_entry));
    assert!(table.matches(&warn_entry));

    table.filter.hidden_levels.insert(LogLevel::Debug);
    assert!(!table.matches(&debug_entry));
    assert!(table.matches(&warn_entry));
}

#[test]
fn the_columns_follow_the_properties() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let harness = |columns: LogColumns| {
        let mut logs = Logs::default();
        let entry = LogEntry {
            time: 1_700_000_000_000_000_000,
            ..create_entry(LogLevel::Info, "speed 100")
        };
        logs.push("", entry);
        let table = LogTable { columns, ..table() };
        // the time base comes from the model
        let mut model = crate::store::MemoryStore::default();
        let hello = proto::Message::Hello(hello(1, None, Some(proto::Clock::Epoch)));
        receive(&mut model, "", &hello);
        let mut time = TimeRange::default();
        time.update(&model, 0.0);
        logs_harness(table, logs, time, egui::vec2(600.0, 300.0))
    };
    let date = TimeBase::Unix.format_dated(1_700_000_000_000_000_000, 3);
    let shown = harness(LogColumns::default());
    shown.get_by_label("speed 100");
    assert!(shown.query_by_label(&date).is_none());
    assert!(
        shown
            .query_by_label(&format!("Component {}", regular::CARET_DOWN))
            .is_none()
    );

    let dated = harness(LogColumns { date: true });
    dated.get_by_label(&date);
}

#[test]
fn the_properties_show_the_date_and_no_component() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        |ui, (table, model): &mut (LogTable, crate::store::MemoryStore)| {
            let connected = std::collections::HashSet::new();
            let context = crate::widgets::view::PropertiesContext {
                store: model,
                connected: &connected,
                plots: &super::super::NO_PLOTS,
            };
            table.properties_ui(ui, &context);
        },
        (LogTable::default(), crate::store::MemoryStore::default()),
    );
    harness.run();
    harness.get_by_label("Date");
    assert!(harness.query_by_label("Component").is_none());
}

#[test]
fn an_old_layout_with_components_loads_without_them() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_SAVED, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    use crate::widgets::view::{View, ViewKind};
    let json = r#"{"name": "Log", "kind": {"Logs": {"paths": ["log/imu"], "filter": {"hidden_levels": ["Debug"], "hidden_components": ["adc"], "message_regex": "", "case_sensitive": false, "auto_scroll": true}, "columns": {"date": true, "component": false}}}}"#;
    let view = serde_json::from_str::<View>(json).unwrap();
    let ViewKind::Logs(table) = view.kind else {
        panic!("not a log table");
    };
    assert_eq!(table.paths, BTreeSet::from(["log/imu".to_owned()]));
    assert_eq!(
        table.filter.hidden_levels,
        BTreeSet::from([LogLevel::Debug])
    );
    assert!(table.columns.date);
    assert!(table.filter.hidden_paths.is_empty());
}

#[test]
fn the_footer_counts_the_shown_records_and_clear_filters_shows_all() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_CLEAR, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut logs = Logs::default();
    logs.push("", at(1, LogLevel::Info, "motor on"));
    logs.push("", at(2, LogLevel::Debug, "motor speed"));
    logs.push("", at(3, LogLevel::Warn, "battery low"));
    let mut harness = filters_harness(table(), logs);
    harness.run();
    harness.get_by_label("3 entries");
    assert!(harness.query_by_label("Clear filters").is_none());
    for (filter, count) in [
        (
            LogFilter {
                hidden_levels: BTreeSet::from([LogLevel::Debug]),
                ..LogFilter::default()
            },
            "2 of 3 entries",
        ),
        (
            LogFilter {
                hidden_paths: paths_of(&[DEFAULT_PATH]),
                ..LogFilter::default()
            },
            "0 of 3 entries",
        ),
        (
            LogFilter {
                message_regex: "motor".to_owned(),
                ..LogFilter::default()
            },
            "2 of 3 entries",
        ),
    ] {
        harness.state_mut().0.filter = filter;
        harness.run();
        harness.get_by_label(count);
        harness.get_by_label("Clear filters").click();
        harness.run();
        harness.get_by_label("3 entries");
        assert!(harness.query_by_label("Clear filters").is_none(), "{count}");
    }
}

#[test]
fn clearing_the_filters_keeps_autoscroll() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_CLEAR, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut filter = LogFilter {
        auto_scroll: false,
        message_regex: "x".to_string(),
        ..LogFilter::default()
    };
    assert!(filter.is_active());
    filter.clear();
    assert!(!filter.is_active());
    assert!(!filter.auto_scroll);
    let mut filter = LogFilter {
        hidden_paths: paths_of(&["log/imu"]),
        ..LogFilter::default()
    };
    assert!(filter.is_active());
    filter.clear();
    assert!(filter.hidden_paths.is_empty());
    assert!(!filter.is_active());
}

#[test]
fn test_regex_filter() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_MESSAGE_FILTER, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK
    let mut table = table();
    let entry1 = create_entry(LogLevel::Info, "connection established to ws://localhost");
    let entry2 = create_entry(LogLevel::Warn, "failed connection retrying");

    table.filter.message_regex = r"^connection.*".to_string();
    table.update_regex_cache();
    assert!(table.matches(&entry1));
    assert!(!table.matches(&entry2));

    // Case sensitivity check
    table.filter.message_regex = r"ESTABLISHED".to_string();
    table.filter.case_sensitive = true;
    table.update_regex_cache();
    assert!(!table.matches(&entry1));

    table.filter.case_sensitive = false;
    table.update_regex_cache();
    assert!(table.matches(&entry1));

    // an invalid pattern is searched as text
    let entry3 = create_entry(LogLevel::Info, "retrying (3 left)");
    table.filter.message_regex = r"(3".to_string();
    table.update_regex_cache();
    assert!(matches!(table.compiled_regex.as_deref(), Some(Err(_))));
    assert!(table.matches(&entry3));
    assert!(!table.matches(&entry1));
}

/// A table, a store with an entry "message {i}" a second for 100 seconds, and the
/// time range over them.
type Timed = (LogTable, crate::store::MemoryStore, TimeRange);

/// The log record "message {second}" at `second`.
fn log_record(second: u64) -> proto::Message {
    let message = format!("message {second}");
    record(second * 1_000_000_000, "", proto::level::INFO, &message)
}

/// A harness showing the entries of [`Timed`], live.
fn timed_harness(auto_scroll: bool) -> Harness<'static, Timed> {
    let mut model = crate::store::MemoryStore::default();
    for second in 0..100u64 {
        receive(&mut model, "", &log_record(second));
    }
    let mut table = table();
    table.filter.auto_scroll = auto_scroll;
    let mut time = TimeRange::default();
    time.update(&model, 0.0);
    let mut harness = harness_builder(egui::vec2(600.0, 300.0)).build_ui_state(
        |ui, (table, model, time): &mut Timed| {
            table.ui(ui, crate::store::Store::logs_in(model, None).data, time);
        },
        (table, model, time),
    );
    harness.run();
    harness
}

/// Whether the entry with `message` shows in the table.
fn shows(harness: &Harness<'_, Timed>, message: &str) -> bool {
    harness.query_by_label(message).is_some()
}

/// Scrolls the wheel over the table by `points`, up if positive.
fn wheel(harness: &mut Harness<'_, Timed>, points: f32) {
    harness.get_by_label("Time").hover();
    let center = harness.get_by_label("Time").rect().center() + egui::vec2(0.0, 120.0);
    harness.hover_at(center);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, points),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
        source: egui::MouseWheelSource::Wheel,
    });
    harness.run_steps(30);
}

/// Adds the entry "message {second}" at `second` and shows it.
fn push(harness: &mut Harness<'_, Timed>, second: u64) {
    let (_, model, time) = harness.state_mut();
    receive(model, "", &log_record(second));
    time.update(model, 0.0);
    harness.run_steps(4);
}

/// Whether the button of the footer shows that the table follows the newest entry.
fn follows(harness: &Harness<'_, Timed>) -> bool {
    let table = &harness.state().0;
    table.filter.auto_scroll && !table.scrolled_away
}

#[test]
fn scrolling_up_stops_following_until_back_at_the_bottom() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = timed_harness(true);
    assert!(shows(&harness, "message 99"));
    assert!(follows(&harness));
    // the wheel scrolls up while live, which stops following
    wheel(&mut harness, 600.0);
    assert!(!shows(&harness, "message 99"));
    assert!(!follows(&harness));
    // also when new entries arrive
    push(&mut harness, 100);
    assert!(!shows(&harness, "message 100"));
    // the button of the footer goes back to the newest entry and follows it
    harness.get_by_label(regular::ARROW_LINE_DOWN).click();
    harness.run_steps(4);
    assert!(shows(&harness, "message 100"));
    assert!(follows(&harness));
    push(&mut harness, 101);
    assert!(shows(&harness, "message 101"));
    // as does scrolling back to the bottom
    wheel(&mut harness, 600.0);
    assert!(!shows(&harness, "message 101"));
    wheel(&mut harness, -10_000.0);
    assert!(shows(&harness, "message 101"));
    assert!(follows(&harness));
    push(&mut harness, 102);
    assert!(shows(&harness, "message 102"));
}

#[test]
fn a_moved_range_scrolls_only_while_following() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = timed_harness(true);
    // live, the table starts at the newest entry
    assert!(shows(&harness, "message 99"));
    harness.state_mut().0.filter.auto_scroll = false;
    // panning pauses: without autoscroll the table stays where it is
    harness.state_mut().2.pan_zoom(20.0, 40.0);
    harness.run_steps(4);
    assert!(!harness.state().2.is_live());
    assert!(shows(&harness, "message 99"));
    assert!(!shows(&harness, "message 40"));
    // with it, the newest entry of the range shows
    harness.state_mut().0.filter.auto_scroll = true;
    harness.state_mut().2.pan_zoom(30.0, 50.0);
    harness.run_steps(4);
    assert!(shows(&harness, "message 50"));
    assert!(!shows(&harness, "message 99"));
}

#[test]
fn a_click_on_an_entry_puts_the_cursor_there() {
    // verifies REQ_LIB_TIME_API, REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW
    // verifies REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = timed_harness(true);
    harness.get_by_label("message 95").click();
    harness.run_steps(4);
    let time = &harness.state().2;
    assert!(!time.is_playing());
    assert_eq!(time.cursor_timestamp(), Some(95_000_000_000));
    // the clicked entry stays where it is
    assert!(shows(&harness, "message 95"));
    assert!(shows(&harness, "message 99"));
}

#[test]
fn the_entry_at_a_cursor_put_elsewhere_scrolls_into_view() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = timed_harness(true);
    assert!(!shows(&harness, "message 10"));
    // e.g. on a plot
    harness.state_mut().2.go_to(10.5);
    harness.run_steps(4);
    assert!(shows(&harness, "message 10"));
    // it stays there, also without autoscroll
    harness.state_mut().0.filter.auto_scroll = false;
    harness.state_mut().2.go_to(60.0);
    harness.run_steps(4);
    assert!(shows(&harness, "message 60"));
    assert!(!shows(&harness, "message 10"));
}

#[test]
fn logs_without_entries_or_checked_logs_show_a_hint() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FILTER_CLEAR
    // verifies REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = harness_builder(egui::vec2(600.0, 300.0)).build_ui_state(
        |ui, table: &mut LogTable| {
            let mut time = TimeRange::default();
            table.ui(ui, &Logs::default(), &mut time);
        },
        LogTable::default(),
    );
    harness.run();
    harness.get_by_label(CHECK_LOGS);
    harness.state_mut().paths = paths_of(&[DEFAULT_PATH]);
    harness.run();
    harness.get_by_label(NO_ENTRIES);
    harness.get_by_label("0 entries");
}

#[test]
fn long_messages_are_cut_to_one_line() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut logs = Logs::default();
    let long = format!("first line\n{}", "and more ".repeat(100));
    logs.push("", create_entry(LogLevel::Info, &long));
    let harness = logs_harness(
        table(),
        logs,
        TimeRange::default(),
        egui::vec2(600.0, 300.0),
    );
    let label = harness.get_by_label_contains("first line");
    let row_height = harness.get_by_label("INFO").rect().height();
    assert!(label.rect().height() <= row_height + 4.0);
    assert!(label.rect().right() <= 600.0);
}

#[test]
fn a_followed_log_shows_whole_rows_only() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    // rows 20 high and 2 apart: 4 rows fit in 90, leaving 2 under them
    assert_eq!(whole_rows_height(90.0, 20.0, 2.0, 10), Some(86.0));
    // all rows fit, or not even one: the body keeps its height
    assert_eq!(whole_rows_height(90.0, 20.0, 2.0, 4), None);
    assert_eq!(whole_rows_height(10.0, 20.0, 2.0, 10), None);
}

#[test]
fn the_autoscroll_button_stays_put_when_clicked() {
    // verifies REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_PATH_FILTER, REQ_VIS_LOG_PICK
    let mut harness = timed_harness(true);
    // a height that holds no whole number of rows
    harness.set_size(egui::vec2(600.0, 311.0));
    harness.run();
    let button =
        |harness: &Harness<'_, Timed>| harness.get_by_label(regular::ARROW_LINE_DOWN).rect();
    let following = button(&harness);
    harness.get_by_label(regular::ARROW_LINE_DOWN).click();
    harness.run_steps(3);
    assert!(!follows(&harness));
    assert_eq!(button(&harness), following);
}

#[test]
fn ctrl_c_copies_the_entry_under_the_pointer() {
    // verifies REQ_VIS_LOG_CURSOR, REQ_VIS_LOG_DEFAULT, REQ_VIS_LOG_FOLLOW, REQ_VIS_LOG_PATH_FILTER
    // verifies REQ_VIS_LOG_PICK, REQ_VIS_LOG_ROWS
    let mut harness = timed_harness(true);
    harness.get_by_label("message 98").hover();
    harness.run();
    harness.event(egui::Event::Copy);
    harness.step();
    let copied = &harness.output().platform_output.commands;
    let [egui::OutputCommand::CopyText(text)] = copied.as_slice() else {
        panic!("one copied text, got {copied:?}");
    };
    assert_eq!(text, "0:01:38.000\tINFO\tlog/default\tmessage 98");
}
